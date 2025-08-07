using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Events;

namespace RustTcpTest
{
    /// <summary>
    /// Network Manager - Like PhotonNetwork but with Rust power!
    /// </summary>
    public class NetworkManager : MonoBehaviour
    {
        [Header("Network Settings")]
        [SerializeField] private string serverAddress = "127.0.0.1:7777";
        [SerializeField] private bool autoConnect = true;
        [SerializeField] private bool enableLogging = true;

        [Header("Global Events")]
        public UnityEvent OnConnectedToServer = new UnityEvent();
        public UnityEvent OnDisconnectedFromServer = new UnityEvent();
        public UnityEvent<string> OnPlayerJoined = new UnityEvent<string>();
        public UnityEvent<string> OnPlayerLeft = new UnityEvent<string>();

        // Static instance - Like PhotonNetwork
        public static NetworkManager Instance { get; private set; }
        public static bool IsConnected => Instance != null && Instance.client.IsConnected;
        public static TcpClient.NetworkStats NetworkStats => Instance?.client.Statistics ?? default;

        private TcpClient client;
        private Dictionary<string, Action<string>> messageHandlers = new Dictionary<string, Action<string>>();

        private void Awake()
        {
            // Singleton pattern
            if (Instance == null)
            {
                Instance = this;
                DontDestroyOnLoad(gameObject);
                InitializeClient();
            }
            else
            {
                Destroy(gameObject);
            }
        }

        private void InitializeClient()
        {
            // Create client component
            client = gameObject.AddComponent<TcpClient>();
            
            // Setup events
            client.OnConnected.AddListener(() => OnConnectedToServer?.Invoke());
            client.OnDisconnected.AddListener(() => OnDisconnectedFromServer?.Invoke());
            client.OnMessageReceived.AddListener(HandleMessage);
            client.OnError.AddListener(Debug.LogError);
        }

        /// <summary>
        /// Connect to server - Like PhotonNetwork.ConnectUsingSettings()
        /// </summary>
        public static void Connect(string address = null)
        {
            if (Instance == null)
            {
                Debug.LogError("[NetworkManager] Instance not found!");
                return;
            }

            Instance.client.Connect(address ?? Instance.serverAddress);
        }

        /// <summary>
        /// Disconnect from server - Like PhotonNetwork.Disconnect()
        /// </summary>
        public static void Disconnect()
        {
            Instance?.client.Disconnect();
        }

        /// <summary>
        /// Send RPC-like message - Like photonView.RPC()
        /// </summary>
        public static void SendRPC(string methodName, object data = null)
        {
            if (!IsConnected)
            {
                Debug.LogWarning("[NetworkManager] Not connected to server!");
                return;
            }

            var message = new NetworkMessage
            {
                type = "RPC",
                method = methodName,
                data = data != null ? JsonUtility.ToJson(data) : null,
                sender = Instance.client.clientId,
                timestamp = DateTime.UtcNow.Ticks
            };

            Instance.client.Send(message);
        }

        /// <summary>
        /// Register RPC handler - Like [PunRPC]
        /// </summary>
        public static void RegisterRPC(string methodName, Action<string> handler)
        {
            if (Instance == null) return;
            Instance.messageHandlers[methodName] = handler;
        }

        /// <summary>
        /// Get ping - Like PhotonNetwork.GetPing()
        /// </summary>
        public static ulong GetPing()
        {
            return Instance?.client.GetPing() ?? 9999;
        }

        private void HandleMessage(string jsonMessage)
        {
            try
            {
                var message = JsonUtility.FromJson<NetworkMessage>(jsonMessage);
                
                if (message.type == "RPC" && messageHandlers.ContainsKey(message.method))
                {
                    messageHandlers[message.method]?.Invoke(message.data);
                }
                else if (message.type == "PlayerJoined")
                {
                    OnPlayerJoined?.Invoke(message.sender);
                }
                else if (message.type == "PlayerLeft")
                {
                    OnPlayerLeft?.Invoke(message.sender);
                }
            }
            catch (Exception e)
            {
                Debug.LogError($"[NetworkManager] Failed to handle message: {e.Message}");
            }
        }

        [System.Serializable]
        private class NetworkMessage
        {
            public string type;
            public string method;
            public string data;
            public string sender;
            public long timestamp;
        }

        private void OnGUI()
        {
            if (!enableLogging) return;

            GUILayout.BeginArea(new Rect(10, 10, 300, 200));
            GUILayout.Label($"Network Status: {(IsConnected ? "Connected" : "Disconnected")}");
            GUILayout.Label($"Ping: {GetPing()}ms");
            
            var stats = NetworkStats;
            GUILayout.Label($"Messages Sent: {stats.messagesSent}");
            GUILayout.Label($"Messages Received: {stats.messagesReceived}");
            
            if (GUILayout.Button(IsConnected ? "Disconnect" : "Connect"))
            {
                if (IsConnected)
                    Disconnect();
                else
                    Connect();
            }
            GUILayout.EndArea();
        }
    }
}