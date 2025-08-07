use csbindgen::Builder;

fn main() {
    println!("cargo:rerun-if-changed=src/lib.rs");
    
    // Generate C# bindings
    if let Err(e) = Builder::default()
        .input_extern_file("src/lib.rs")
        .csharp_dll_name("rust_tcp_test")
        .csharp_namespace("RustTcpTest")
        .csharp_class_name("NativeMethods")
        .generate_csharp_file("bindings/RustTcpTest.cs")
    {
        println!("cargo:warning=Failed to generate C# bindings: {}", e);
    } else {
        println!("Generated C# bindings at: bindings/RustTcpTest.cs");
    }
}