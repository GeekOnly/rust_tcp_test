using System;
using System.Runtime.InteropServices;
using UnityEngine;

namespace RustTcpTest
{
    /// <summary>
    /// High-performance TCP client powered by Rust
    /// </summary>
    public class TcpClient : IDisposable
    {
        private ulong handle;
        private bool disposed = false;

        [StructLayout(LayoutKind.Sequential)]
        public struct Stats
        {
            public ulong messages_sent;
            public ulong messages_received;
            public ulong bytes_sent;
            public ulong bytes_received;
            public ulong latency_ms;
        }

        public TcpClient(string clientId = null)
        {
            handle = NativeMethods.tcp_client_create(clientId);
            if (handle == 0)
            {
                throw new Exception("Failed to create TCP client");
            }
        }

        public bool Connect(string address)
        {
            return NativeMethods.tcp_client_connect(handle, address) == 0;
        }

        public bool SendText(string text)
        {
            return NativeMethods.tcp_client_send_text(handle, text) == 0;
        }

        public ulong Ping()
        {
            return NativeMethods.tcp_client_ping(handle);
        }

        public Stats GetStats()
        {
            var stats = new Stats();
            NativeMethods.tcp_client_get_stats(handle, ref stats);
            return stats;
        }

        public bool Disconnect()
        {
            return NativeMethods.tcp_client_disconnect(handle) == 0;
        }

        public void Dispose()
        {
            if (!disposed)
            {
                NativeMethods.tcp_client_destroy(handle);
                disposed = true;
            }
        }

        ~TcpClient()
        {
            Dispose();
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