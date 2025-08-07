using UnityEngine;
using UnityEditor;
using RustTcpTest;

[CustomEditor(typeof(NetworkManager))]
public class NetworkManagerEditor : Editor
{
    private NetworkManager networkManager;
    private bool showStats = true;
    private bool showEvents = true;

    private void OnEnable()
    {
        networkManager = (NetworkManager)target;
    }

    public override void OnInspectorGUI()
    {
        // Header like Photon
        EditorGUILayout.Space();
        GUILayout.BeginHorizontal();
        GUILayout.FlexibleSpace();
        GUIStyle headerStyle = new GUIStyle(GUI.skin.label);
        headerStyle.fontSize = 16;
        headerStyle.fontStyle = FontStyle.Bold;
        headerStyle.normal.textColor = Color.cyan;
        GUILayout.Label("🚀 Rust TCP Network Manager", headerStyle);
        GUILayout.FlexibleSpace();
        GUILayout.EndHorizontal();
        
        EditorGUILayout.Space();

        // Connection Status (like Photon's status display)
        DrawConnectionStatus();
        
        EditorGUILayout.Space();
        
        // Default inspector
        DrawDefaultInspector();
        
        EditorGUILayout.Space();
        
        // Runtime controls
        if (Application.isPlaying)
        {
            DrawRuntimeControls();
        }
        
        // Statistics
        showStats = EditorGUILayout.Foldout(showStats, "📊 Network Statistics", true);
        if (showStats)
        {
            DrawNetworkStats();
        }
        
        // Events
        showEvents = EditorGUILayout.Foldout(showEvents, "🎯 Network Events", true);
        if (showEvents)
        {
            DrawNetworkEvents();
        }
        
        // Help box
        EditorGUILayout.HelpBox(
            "🎮 Usage: NetworkManager.Connect() to connect, NetworkManager.SendRPC() to send messages!\n" +
            "📚 Check Documentation for complete API reference.",
            MessageType.Info
        );
    }

    private void DrawConnectionStatus()
    {
        EditorGUILayout.BeginVertical(EditorStyles.helpBox);
        
        GUILayout.Label("Connection Status", EditorStyles.boldLabel);
        
        if (Application.isPlaying && NetworkManager.Instance != null)
        {
            bool isConnected = NetworkManager.IsConnected;
            
            // Status indicator
            GUIStyle statusStyle = new GUIStyle(GUI.skin.label);
            statusStyle.normal.textColor = isConnected ? Color.green : Color.red;
            statusStyle.fontStyle = FontStyle.Bold;
            
            EditorGUILayout.BeginHorizontal();
            GUILayout.Label("Status:", GUILayout.Width(60));
            GUILayout.Label(isConnected ? "🟢 Connected" : "🔴 Disconnected", statusStyle);
            EditorGUILayout.EndHorizontal();
            
            if (isConnected)
            {
                EditorGUILayout.BeginHorizontal();
                GUILayout.Label("Ping:", GUILayout.Width(60));
                GUILayout.Label($"{NetworkManager.GetPing()}ms");
                EditorGUILayout.EndHorizontal();
            }
        }
        else
        {
            EditorGUILayout.LabelField("Status:", "⏸️ Not Playing");
        }
        
        EditorGUILayout.EndVertical();
    }

    private void DrawRuntimeControls()
    {
        EditorGUILayout.BeginVertical(EditorStyles.helpBox);
        GUILayout.Label("Runtime Controls", EditorStyles.boldLabel);
        
        EditorGUILayout.BeginHorizontal();
        
        if (NetworkManager.IsConnected)
        {
            if (GUILayout.Button("🔌 Disconnect", GUILayout.Height(30)))
            {
                NetworkManager.Disconnect();
            }
            
            if (GUILayout.Button("📡 Test Ping", GUILayout.Height(30)))
            {
                ulong ping = NetworkManager.GetPing();
                Debug.Log($"[NetworkManager] Ping: {ping}ms");
            }
        }
        else
        {
            if (GUILayout.Button("🚀 Connect", GUILayout.Height(30)))
            {
                NetworkManager.Connect();
            }
        }
        
        EditorGUILayout.EndHorizontal();
        EditorGUILayout.EndVertical();
    }

    private void DrawNetworkStats()
    {
        EditorGUILayout.BeginVertical(EditorStyles.helpBox);
        
        if (Application.isPlaying && NetworkManager.Instance != null)
        {
            var stats = NetworkManager.NetworkStats;
            
            EditorGUILayout.LabelField("Messages Sent:", stats.messagesSent.ToString());
            EditorGUILayout.LabelField("Messages Received:", stats.messagesReceived.ToString());
            EditorGUILayout.LabelField("Bytes Sent:", FormatBytes(stats.bytesSent));
            EditorGUILayout.LabelField("Bytes Received:", FormatBytes(stats.bytesReceived));
            EditorGUILayout.LabelField("Latency:", $"{stats.latencyMs}ms");
        }
        else
        {
            EditorGUILayout.LabelField("Statistics available during play mode");
        }
        
        EditorGUILayout.EndVertical();
    }

    private void DrawNetworkEvents()
    {
        EditorGUILayout.BeginVertical(EditorStyles.helpBox);
        
        if (networkManager != null)
        {
            SerializedProperty onConnected = serializedObject.FindProperty("OnConnectedToServer");
            SerializedProperty onDisconnected = serializedObject.FindProperty("OnDisconnectedFromServer");
            SerializedProperty onPlayerJoined = serializedObject.FindProperty("OnPlayerJoined");
            SerializedProperty onPlayerLeft = serializedObject.FindProperty("OnPlayerLeft");
            
            EditorGUILayout.PropertyField(onConnected);
            EditorGUILayout.PropertyField(onDisconnected);
            EditorGUILayout.PropertyField(onPlayerJoined);
            EditorGUILayout.PropertyField(onPlayerLeft);
            
            serializedObject.ApplyModifiedProperties();
        }
        
        EditorGUILayout.EndVertical();
    }

    private string FormatBytes(ulong bytes)
    {
        if (bytes < 1024) return $"{bytes} B";
        if (bytes < 1024 * 1024) return $"{bytes / 1024f:F1} KB";
        return $"{bytes / (1024f * 1024f):F1} MB";
    }

    // Auto-refresh during play mode
    public override bool RequiresConstantRepaint()
    {
        return Application.isPlaying;
    }
}