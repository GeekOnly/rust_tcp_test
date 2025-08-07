using System;
using System.Collections;
using System.Runtime.InteropServices;
using UnityEngine;
using UnityEngine.Events;
using System.Text;

namespace RustTcpTest
{
    /// <summary>
    /// High-performance TCP client powered by Rust - Easy as Photon!
    /// </summary>
    public class TcpClient : MonoBehaviour, IDisposable
    {
        [Header("Connection Settings")]
        [SerializeField] private string serverAddress = "127.0.0.1:7777";
        [SerializeField] private string clientId = "";
        [SerializeField] private bool autoConnect = true;
        [SerializeField] private bool enableLogging = true;

        [Header("Events - Like Photon!")]
        public UnityEvent OnConnected = new UnityEvent();
        public UnityEvent OnDisconnected = new UnityEvent();
        public UnityEvent<string> OnMessageReceived = new UnityEvent<string>();
        public UnityEvent<string> OnError = new UnityEvent<string>();

        private ulong handle;
        private bool disposed = false;
        private bool isConnected = false;
        private Coroutine messagePolling;

        [System.Serializable]
        public struct NetworkStats
        {
            public ulong messagesSent;
            public ulong messagesReceived;
            public ulong bytesSent;
            public ulong bytesReceived;
            public ulong latencyMs;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct Stats
        {
            public ulong messages_sent;
            public ulong messages_received;
            public ulong bytes_sent;
            public ulong bytes_received;
            public ulong latency_ms;
        }

        // Properties - Like Photon!
        public bool IsConnected => isConnected;
        public string ServerAddress => serverAddress;
        public NetworkStats Statistics => GetNetworkStats();

        private void Start()
        {
            if (enableLogging)
                NativeMethods.init_logging();

            if (string.IsNullOrEmpty(clientId))
                clientId = $"Unity-{SystemInfo.deviceUniqueIdentifier}";

            handle = NativeMethods.tcp_client_create(clientId);
            if (handle == 0)
            {
                OnError?.Invoke("Failed to create TCP client");
                return;
            }

            if (autoConnect)
                Connect();
        }

        /// <summary>
        /// Connect to server - As easy as PhotonNetwork.ConnectUsingSettings()!
        /// </summary>
        public void Connect(string address = null)
        {
            if (isConnected) return;

            string targetAddress = address ?? serverAddress;
            StartCoroutine(ConnectAsync(targetAddress));
        }

        private IEnumerator ConnectAsync(string address)
        {
            if (enableLogging)
                Debug.Log($"[RustTCP] Connecting to {address}...");

            bool success = NativeMethods.tcp_client_connect(handle, address) == 0;
            
            yield return new WaitForSeconds(0.1f); // Give time for connection

            if (success)
            {
                isConnected = true;
                OnConnected?.Invoke();
                messagePolling = StartCoroutine(PollMessages());
                
                if (enableLogging)
                    Debug.Log($"[RustTCP] Connected successfully!");
            }
            else
            {
                OnError?.Invoke($"Failed to connect to {address}");
            }
        }

        /// <summary>
        /// Send message - Like photonView.RPC()!
        /// </summary>
        public void Send(string message)
        {
            if (!isConnected)
            {
                OnError?.Invoke("Not connected to server");
                return;
            }

            bool success = NativeMethods.tcp_client_send_text(handle, message) == 0;
            if (!success && enableLogging)
            {
                Debug.LogWarning("[RustTCP] Failed to send message");
            }
        }

        /// <summary>
        /// Send object as JSON - Like Photon's object serialization!
        /// </summary>
        public void Send<T>(T data) where T : class
        {
            try
            {
                string json = JsonUtility.ToJson(data);
                Send(json);
            }
            catch (Exception e)
            {
                OnError?.Invoke($"Failed to serialize object: {e.Message}");
            }
        }

        /// <summary>
        /// Get ping latency - Like PhotonNetwork.GetPing()!
        /// </summary>
        public ulong GetPing()
        {
            if (!isConnected) return 9999;
            return NativeMethods.tcp_client_ping(handle);
        }

        private NetworkStats GetNetworkStats()
        {
            var stats = new Stats();
            NativeMethods.tcp_client_get_stats(handle, ref stats);
            
            return new NetworkStats
            {
                messagesSent = stats.messages_sent,
                messagesReceived = stats.messages_received,
                bytesSent = stats.bytes_sent,
                bytesReceived = stats.bytes_received,
                latencyMs = stats.latency_ms
            };
        }

        private IEnumerator PollMessages()
        {
            // Note: In a real implementation, you'd need message receiving from Rust
            // This is a placeholder for the polling mechanism
            while (isConnected)
            {
                yield return new WaitForSeconds(0.1f);
                // Poll for incoming messages here
            }
        }

        /// <summary>
        /// Disconnect - Like PhotonNetwork.Disconnect()!
        /// </summary>
        public void Disconnect()
        {
            if (!isConnected) return;

            isConnected = false;
            
            if (messagePolling != null)
            {
                StopCoroutine(messagePolling);
                messagePolling = null;
            }

            bool success = NativeMethods.tcp_client_disconnect(handle) == 0;
            OnDisconnected?.Invoke();

            if (enableLogging)
                Debug.Log("[RustTCP] Disconnected from server");
        }

        private void OnDestroy()
        {
            Dispose();
        }

        public void Dispose()
        {
            if (!disposed)
            {
                Disconnect();
                NativeMethods.tcp_client_destroy(handle);
                disposed = true;
            }
        }

        private void OnApplicationPause(bool pauseStatus)
        {
            if (pauseStatus && isConnected)
            {
                Disconnect();
            }
        }

        private void OnApplicationFocus(bool hasFocus)
        {
            if (!hasFocus && isConnected)
            {
                // Optional: Disconnect when losing focus
            }
        }
    }

    internal static class NativeMethods
    {
        const string DLL_NAME = "rust_tcp_test";

        [DllImport(DLL_NAME)]
        public static extern ulong tcp_client_create(string client_id);

        [DllImport(DLL_NAME)]
        public static extern int tcp_client_connect(ulong handle, string address);

        [DllImport(DLL_NAME)]
        public static extern int tcp_client_send_text(ulong handle, string text);

        [DllImport(DLL_NAME)]
        public static extern ulong tcp_client_ping(ulong handle);

        [DllImport(DLL_NAME)]
        public static extern int tcp_client_get_stats(ulong handle, ref TcpClient.Stats stats);

        [DllImport(DLL_NAME)]
        public static extern int tcp_client_disconnect(ulong handle);

        [DllImport(DLL_NAME)]
        public static extern void tcp_client_destroy(ulong handle);

        [DllImport(DLL_NAME)]
        public static extern void init_logging();

        [DllImport(DLL_NAME)]
        public static extern IntPtr get_version();

        [DllImport(DLL_NAME)]
        public static extern void free_string(IntPtr ptr);
    }
}