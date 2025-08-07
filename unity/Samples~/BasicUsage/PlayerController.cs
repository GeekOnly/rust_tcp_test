using UnityEngine;
using RustTcpTest;

/// <summary>
/// Player Controller - As easy as Photon!
/// Compare with PhotonTransformView
/// </summary>
public class PlayerController : MonoBehaviour
{
    [Header("Movement")]
    public float moveSpeed = 5f;
    public float rotationSpeed = 180f;

    private Vector3 networkPosition;
    private Quaternion networkRotation;

    private void Start()
    {
        // Register RPC handlers - Like [PunRPC] attributes
        NetworkManager.RegisterRPC("UpdatePosition", OnUpdatePosition);
        NetworkManager.RegisterRPC("PlayerAction", OnPlayerAction);
    }

    private void Update()
    {
        if (!NetworkManager.IsConnected) return;

        HandleInput();
        SmoothNetworkMovement();
    }

    private void HandleInput()
    {
        // Movement input
        float horizontal = Input.GetAxis("Horizontal");
        float vertical = Input.GetAxis("Vertical");

        if (Mathf.Abs(horizontal) > 0.1f || Mathf.Abs(vertical) > 0.1f)
        {
            // Move locally
            Vector3 movement = new Vector3(horizontal, 0, vertical) * moveSpeed * Time.deltaTime;
            transform.Translate(movement);

            // Send to network - Like photonView.RPC()
            var positionData = new PositionData
            {
                position = transform.position,
                rotation = transform.rotation,
                playerId = "Player1" // In real game, use actual player ID
            };

            NetworkManager.SendRPC("UpdatePosition", positionData);
        }

        // Action input
        if (Input.GetKeyDown(KeyCode.Space))
        {
            NetworkManager.SendRPC("PlayerAction", new { action = "jump", playerId = "Player1" });
        }
    }

    private void SmoothNetworkMovement()
    {
        // Smooth interpolation to network position
        transform.position = Vector3.Lerp(transform.position, networkPosition, Time.deltaTime * 10f);
        transform.rotation = Quaternion.Lerp(transform.rotation, networkRotation, Time.deltaTime * 10f);
    }

    // RPC Handler - Like [PunRPC] method
    private void OnUpdatePosition(string jsonData)
    {
        try
        {
            var data = JsonUtility.FromJson<PositionData>(jsonData);
            
            // Don't update own position
            if (data.playerId == "Player1") return;

            networkPosition = data.position;
            networkRotation = data.rotation;
        }
        catch (System.Exception e)
        {
            Debug.LogError($"Failed to parse position data: {e.Message}");
        }
    }

    // RPC Handler - Like [PunRPC] method
    private void OnPlayerAction(string jsonData)
    {
        try
        {
            var data = JsonUtility.FromJson<ActionData>(jsonData);
            Debug.Log($"Player {data.playerId} performed action: {data.action}");

            // Handle the action (e.g., play jump animation)
            if (data.action == "jump")
            {
                // Play jump effect
                Debug.Log("Player jumped!");
            }
        }
        catch (System.Exception e)
        {
            Debug.LogError($"Failed to parse action data: {e.Message}");
        }
    }

    [System.Serializable]
    private class PositionData
    {
        public Vector3 position;
        public Quaternion rotation;
        public string playerId;
    }

    [System.Serializable]
    private class ActionData
    {
        public string action;
        public string playerId;
    }
}