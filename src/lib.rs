use std::os::raw::{c_char, c_int};
use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use tokio::runtime::Runtime;

pub mod message;
pub mod client;
pub mod server;

use client::TcpClient;
use server::TcpServer;
use message::NetworkMessage;

// Global state management
lazy_static::lazy_static! {
    static ref RUNTIME: Runtime = Runtime::new().unwrap();
    static ref CLIENTS: Arc<Mutex<HashMap<usize, TcpClient>>> = Arc::new(Mutex::new(HashMap::new()));
    static ref SERVERS: Arc<Mutex<HashMap<usize, TcpServer>>> = Arc::new(Mutex::new(HashMap::new()));
}

#[repr(C)]
pub struct FFIStats {
    pub messages_sent: u64,
    pub messages_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub latency_ms: u64,
}

// Client FFI Functions
#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_create(client_id: *const c_char) -> usize {
    let client_id_str = if client_id.is_null() {
        uuid::Uuid::new_v4().to_string()
    } else {
        unsafe {
            match CStr::from_ptr(client_id).to_str() {
                Ok(s) => s.to_string(),
                Err(_) => return 0,
            }
        }
    };
    
    let client = TcpClient::with_client_id(client_id_str);
    let client_handle = Box::into_raw(Box::new(client)) as usize;
    
    let mut clients = CLIENTS.lock().unwrap();
    clients.insert(client_handle, unsafe { *Box::from_raw(client_handle as *mut TcpClient) });
    
    client_handle
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_connect(client_handle: usize, address: *const c_char) -> c_int {
    if address.is_null() {
        return -1;
    }
    
    let address_str = unsafe {
        match CStr::from_ptr(address).to_str() {
            Ok(s) => s,
            Err(_) => return -2,
        }
    };
    
    RUNTIME.block_on(async {
        let mut clients = CLIENTS.lock().unwrap();
        if let Some(client) = clients.get_mut(&client_handle) {
            match client.connect(address_str).await {
                Ok(_) => 0,
                Err(_) => -3,
            }
        } else {
            -4
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_send_text(
    client_handle: usize, 
    text: *const c_char
) -> c_int {
    if text.is_null() {
        return -1;
    }
    
    let text_str = unsafe {
        match CStr::from_ptr(text).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return -2,
        }
    };
    
    RUNTIME.block_on(async {
        let mut clients = CLIENTS.lock().unwrap();
        if let Some(client) = clients.get_mut(&client_handle) {
            match client.send_text(text_str).await {
                Ok(_) => 0,
                Err(_) => -3,
            }
        } else {
            -4
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_ping(client_handle: usize) -> u64 {
    RUNTIME.block_on(async {
        let mut clients = CLIENTS.lock().unwrap();
        if let Some(client) = clients.get_mut(&client_handle) {
            client.ping().await.unwrap_or(u64::MAX)
        } else {
            u64::MAX
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_get_stats(client_handle: usize, stats: *mut FFIStats) -> c_int {
    if stats.is_null() {
        return -1;
    }
    
    RUNTIME.block_on(async {
        let clients = CLIENTS.lock().unwrap();
        if let Some(client) = clients.get(&client_handle) {
            let client_stats = client.get_stats().await;
            
            unsafe {
                (*stats).messages_sent = client_stats.messages_sent;
                (*stats).messages_received = client_stats.messages_received;
                (*stats).bytes_sent = client_stats.bytes_sent;
                (*stats).bytes_received = client_stats.bytes_received;
                (*stats).latency_ms = client_stats.last_ping_latency_ms;
            }
            0
        } else {
            -2
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_disconnect(client_handle: usize) -> c_int {
    RUNTIME.block_on(async {
        let mut clients = CLIENTS.lock().unwrap();
        if let Some(client) = clients.get_mut(&client_handle) {
            match client.disconnect().await {
                Ok(_) => 0,
                Err(_) => -1,
            }
        } else {
            -2
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_client_destroy(client_handle: usize) {
    let mut clients = CLIENTS.lock().unwrap();
    clients.remove(&client_handle);
}

// Server FFI Functions
#[unsafe(no_mangle)]
pub extern "C" fn tcp_server_create(address: *const c_char) -> usize {
    if address.is_null() {
        return 0;
    }
    
    let address_str = unsafe {
        match CStr::from_ptr(address).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return 0,
        }
    };
    
    let server = TcpServer::new(address_str);
    let server_handle = Box::into_raw(Box::new(server)) as usize;
    
    let mut servers = SERVERS.lock().unwrap();
    servers.insert(server_handle, unsafe { *Box::from_raw(server_handle as *mut TcpServer) });
    
    server_handle
}

#[unsafe(no_mangle)]
pub extern "C" fn tcp_server_start(server_handle: usize) -> c_int {
    // Note: This should be called in a separate thread as it blocks
    RUNTIME.block_on(async {
        let servers = SERVERS.lock().unwrap();
        if let Some(server) = servers.get(&server_handle) {
            match server.start().await {
                Ok(_) => 0,
                Err(_) => -1,
            }
        } else {
            -2
        }
    })
}

// Utility functions
#[unsafe(no_mangle)]
pub extern "C" fn init_logging() {
    env_logger::init();
    log::info!("Rust TCP library initialized");
}

#[unsafe(no_mangle)]
pub extern "C" fn get_version() -> *mut c_char {
    let version = env!("CARGO_PKG_VERSION");
    match CString::new(version) {
        Ok(c_string) => c_string.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}