//! Admin module - Command interface and compliance kill-switch

use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum AdminError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Authorization denied: {0}")]
    AuthorizationDenied(String),
    #[error("User not found: {0}")]
    UserNotFound(String),
    #[error("Invalid command: {0}")]
    InvalidCommand(String),
    #[error("Operation timeout")]
    Timeout,
}

/// Ban status for a user
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BanStatus {
    Active,
    Banned,
    Suspended,
    UnderReview,
}

/// Admin command types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum AdminCommand {
    Ban { user_id: String, reason: String },
    Unban { user_id: String },
    Suspend { user_id: String, duration_hours: u32 },
    RevokeAccess { ip_address: String },
    GrantAccess { user_id: String },
    LockEngine { user_id: String },
    UnlockEngine { user_id: String },
    QueryStatus { user_id: String },
    ForceShutdown { user_id: String },
}

/// Admin response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdminResponse {
    pub success: bool,
    pub message: String,
    pub timestamp: DateTime<Utc>,
    pub command_id: String,
    pub data: Option<serde_json::Value>,
}

impl AdminResponse {
    pub fn success(message: &str) -> Self {
        Self {
            success: true,
            message: message.to_string(),
            timestamp: Utc::now(),
            command_id: Uuid::new_v4().to_string(),
            data: None,
        }
    }
    
    pub fn failure(message: &str) -> Self {
        Self {
            success: false,
            message: message.to_string(),
            timestamp: Utc::now(),
            command_id: Uuid::new_v4().to_string(),
            data: None,
        }
    }
}

/// User ban record
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BanRecord {
    pub user_id: String,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub status: BanStatus,
    pub reason: String,
    pub banned_at: DateTime<Utc>,
    pub banned_by: String,
    pub expires_at: Option<DateTime<Utc>>,
}

/// Admin client for remote control channel
pub struct AdminClient {
    server_url: Arc<RwLock<String>>,
    local_bans: Arc<RwLock<Vec<BanRecord>>>,
    is_connected: Arc<RwLock<bool>>,
    admin_token: Arc<RwLock<Option<String>>>,
}

impl AdminClient {
    /// Create new admin client
    pub fn new(server_url: &str) -> Self {
        Self {
            server_url: Arc::new(RwLock::new(server_url.to_string())),
            local_bans: Arc::new(RwLock::new(Vec::new())),
            is_connected: Arc::new(RwLock::new(false)),
            admin_token: Arc::new(RwLock::new(None)),
        }
    }
    
    /// Connect to admin server
    pub async fn connect(&self, token: &str) -> Result<(), AdminError> {
        // In production, establish actual connection to admin server
        log::info!("Connecting to admin server at {}", 
            self.server_url.read().await.as_str());
        
        *self.admin_token.write().await = Some(token.to_string());
        *self.is_connected.write().await = true;
        
        Ok(())
    }
    
    /// Disconnect from admin server
    pub async fn disconnect(&self) {
        *self.is_connected.write().await = false;
        *self.admin_token.write().await = None;
    }
    
    /// Send command to admin server
    pub async fn send_command(&self, command: AdminCommand) -> Result<AdminResponse, AdminError> {
        if !*self.is_connected.read().await {
            return Err(AdminError::ConnectionFailed("Not connected to admin server".to_string()));
        }
        
        // Simulate command processing
        let response = match &command {
            AdminCommand::Ban { user_id, reason } => {
                self.add_ban_record(user_id, reason).await;
                AdminResponse::success(&format!("User {} banned", user_id))
            }
            AdminCommand::Unban { user_id } => {
                self.remove_ban_record(user_id).await;
                AdminResponse::success(&format!("User {} unbanned", user_id))
            }
            AdminCommand::QueryStatus { user_id } => {
                let status = self.check_user_status(user_id).await;
                AdminResponse {
                    success: true,
                    message: format!("Status for user {}", user_id),
                    timestamp: Utc::now(),
                    command_id: Uuid::new_v4().to_string(),
                    data: Some(serde_json::json!({ "status": format!("{:?}", status) })),
                }
            }
            _ => AdminResponse::success("Command processed"),
        };
        
        log::info!("Command sent: {:?}", command);
        Ok(response)
    }
    
    /// Check if user is banned
    pub async fn is_user_banned(&self, user_id: &str) -> bool {
        let bans = self.local_bans.read().await;
        bans.iter().any(|b| b.user_id == user_id && b.status == BanStatus::Banned)
    }
    
    /// Check if IP is banned
    pub async fn is_ip_banned(&self, ip: &str) -> bool {
        let bans = self.local_bans.read().await;
        bans.iter().any(|b| {
            (b.ipv4.as_ref().map(|s| s.as_str()) == Some(ip)) ||
            (b.ipv6.as_ref().map(|s| s.as_str()) == Some(ip))
        })
    }
    
    /// Get ban status for user
    pub async fn check_user_status(&self, user_id: &str) -> BanStatus {
        let bans = self.local_bans.read().await;
        if let Some(ban) = bans.iter().find(|b| b.user_id == user_id) {
            // Check if suspension has expired
            if let Some(expires) = ban.expires_at {
                if Utc::now() > expires && ban.status == BanStatus::Suspended {
                    return BanStatus::Active;
                }
            }
            ban.status
        } else {
            BanStatus::Active
        }
    }
    
    /// Add ban record (called by admin or received from server)
    pub async fn add_ban_record(&self, user_id: &str, reason: &str) {
        let mut bans = self.local_bans.write().await;
        bans.retain(|b| b.user_id != user_id); // Remove existing
        
        bans.push(BanRecord {
            user_id: user_id.to_string(),
            ipv4: None,
            ipv6: None,
            status: BanStatus::Banned,
            reason: reason.to_string(),
            banned_at: Utc::now(),
            banned_by: "admin".to_string(),
            expires_at: None,
        });
        
        log::warn!("User {} banned: {}", user_id, reason);
    }
    
    /// Remove ban record
    pub async fn remove_ban_record(&self, user_id: &str) {
        let mut bans = self.local_bans.write().await;
        bans.retain(|b| b.user_id != user_id);
        log::info!("User {} unbanned", user_id);
    }
    
    /// Apply kill-switch if user is banned
    pub async fn enforce_compliance(&self, user_id: &str) -> bool {
        if self.is_user_banned(user_id).await {
            log::error!("COMPLIANCE KILL-SWITCH: User {} is banned - locking engine", user_id);
            return true;
        }
        false
    }
    
    /// Capture tamper attempt
    pub async fn capture_tamper_attempt(&self, user_id: &str, action: &str) {
        log::critical!("TAMPER DETECTED: User {} attempted {}", user_id, action);
        
        // Auto-ban on tamper detection
        self.add_ban_record(user_id, &format!("Tamper attempt: {}", action)).await;
    }
}

impl Default for AdminClient {
    fn default() -> Self {
        Self::new("http://localhost:8080/admin")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_client_creation() {
        let client = AdminClient::new("http://test:8080");
        assert!(!*client.is_connected.read().await);
    }

    #[tokio::test]
    async fn test_ban_unban_flow() {
        let client = AdminClient::default();
        
        // Initially not banned
        assert!(!client.is_user_banned("user123").await);
        
        // Ban user
        client.add_ban_record("user123", "Test ban").await;
        assert!(client.is_user_banned("user123").await);
        
        // Unban user
        client.remove_ban_record("user123").await;
        assert!(!client.is_user_banned("user123").await);
    }

    #[tokio::test]
    async fn test_compliance_enforcement() {
        let client = AdminClient::default();
        
        // Not banned - should return false
        assert!(!client.enforce_compliance("user123").await);
        
        // Ban and check
        client.add_ban_record("user123", "Compliance test").await;
        assert!(client.enforce_compliance("user123").await);
    }

    #[tokio::test]
    async fn test_admin_commands() {
        let client = AdminClient::new("http://test:8080");
        client.connect("test_token").await.unwrap();
        
        let cmd = AdminCommand::Ban {
            user_id: "test_user".to_string(),
            reason: "Testing".to_string(),
        };
        
        let response = client.send_command(cmd).await.unwrap();
        assert!(response.success);
        
        assert!(client.is_user_banned("test_user").await);
    }
}
