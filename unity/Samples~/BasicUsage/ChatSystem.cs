using UnityEngine;
using UnityEngine.UI;
using RustTcpTest;
using System.Collections.Generic;

/// <summary>
/// Chat System - Like Photon Chat but simpler!
/// </summary>
public class ChatSystem : MonoBehaviour
{
    [Header("UI References")]
    public InputField messageInput;
    public Text chatDisplay;
    public Button sendButton;
    public ScrollRect scrollRect;

    [Header("Settings")]
    public int maxMessages = 50;
    public string playerName = "Player";

    private List<string> chatMessages = new List<string>();

    private void Start()
    {
        // Setup UI
        sendButton.onClick.AddListener(SendMessage);
        messageInput.onEndEdit.AddListener(OnInputEndEdit);

        // Register chat RPC - Like [PunRPC]
        NetworkManager.RegisterRPC("ChatMessage", OnChatMessage);

        // Listen to network events
        if (NetworkManager.Instance != null)
        {
            NetworkManager.Instance.OnConnectedToServer.AddListener(OnConnected);
            NetworkManager.Instance.OnDisconnectedFromServer.AddListener(OnDisconnected);
            NetworkManager.Instance.OnPlayerJoined.AddListener(OnPlayerJoined);
            NetworkManager.Instance.OnPlayerLeft.AddListener(OnPlayerLeft);
        }
    }

    private void OnInputEndEdit(string text)
    {
        if (Input.GetKeyDown(KeyCode.Return) || Input.GetKeyDown(KeyCode.KeypadEnter))
        {
            SendMessage();
        }
    }

    public void SendMessage()
    {
        if (string.IsNullOrEmpty(messageInput.text)) return;
        if (!NetworkManager.IsConnected)
        {
            AddChatMessage("System", "Not connected to server!");
            return;
        }

        string message = messageInput.text;
        messageInput.text = "";

        // Send chat message - Like photonView.RPC()
        var chatData = new ChatData
        {
            playerName = playerName,
            message = message,
            timestamp = System.DateTime.Now.ToString("HH:mm:ss")
        };

        NetworkManager.SendRPC("ChatMessage", chatData);

        // Add to local chat immediately
        AddChatMessage(playerName, message);
    }

    // RPC Handler - Like [PunRPC]
    private void OnChatMessage(string jsonData)
    {
        try
        {
            var data = JsonUtility.FromJson<ChatData>(jsonData);
            
            // Don't add own messages twice
            if (data.playerName == playerName) return;

            AddChatMessage(data.playerName, data.message);
        }
        catch (System.Exception e)
        {
            Debug.LogError($"Failed to parse chat message: {e.Message}");
        }
    }

    private void AddChatMessage(string sender, string message)
    {
        string timestamp = System.DateTime.Now.ToString("HH:mm:ss");
        string formattedMessage = $"[{timestamp}] <color=yellow>{sender}</color>: {message}";
        
        chatMessages.Add(formattedMessage);

        // Limit message history
        if (chatMessages.Count > maxMessages)
        {
            chatMessages.RemoveAt(0);
        }

        UpdateChatDisplay();
    }

    private void UpdateChatDisplay()
    {
        chatDisplay.text = string.Join("\n", chatMessages);
        
        // Auto-scroll to bottom
        Canvas.ForceUpdateCanvases();
        scrollRect.verticalNormalizedPosition = 0f;
    }

    // Network event handlers
    private void OnConnected()
    {
        AddChatMessage("System", "Connected to server!");
    }

    private void OnDisconnected()
    {
        AddChatMessage("System", "Disconnected from server!");
    }

    private void OnPlayerJoined(string playerId)
    {
        AddChatMessage("System", $"{playerId} joined the game");
    }

    private void OnPlayerLeft(string playerId)
    {
        AddChatMessage("System", $"{playerId} left the game");
    }

    [System.Serializable]
    private class ChatData
    {
        public string playerName;
        public string message;
        public string timestamp;
    }
}