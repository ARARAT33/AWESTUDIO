//! Network module - Networking utilities

use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum NetworkError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Timeout: {0}")]
    Timeout(String),
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
}

/// Network connection state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
}

/// Network manager for handling connections
pub struct NetworkManager {
    state: Arc<RwLock<ConnectionState>>,
    connected_peers: Arc<RwLock<Vec<String>>>,
}

impl NetworkManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(ConnectionState::Disconnected)),
            connected_peers: Arc::new(RwLock::new(Vec::new())),
        }
    }
    
    /// Connect to a peer
    pub async fn connect(&self, address: &str) -> Result<(), NetworkError> {
        *self.state.write().await = ConnectionState::Connecting;
        
        // Simulate connection
        log::info!("Connecting to {}", address);
        
        *self.state.write().await = ConnectionState::Connected;
        self.connected_peers.write().await.push(address.to_string());
        
        Ok(())
    }
    
    /// Disconnect from all peers
    pub async fn disconnect(&self) {
        *self.state.write().await = ConnectionState::Disconnected;
        self.connected_peers.write().await.clear();
    }
    
    /// Get connection state
    pub async fn get_state(&self) -> ConnectionState {
        *self.state.read().await
    }
    
    /// Get connected peers
    pub async fn get_peers(&self) -> Vec<String> {
        self.connected_peers.read().await.clone()
    }
}

impl Default for NetworkManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connection() {
        let manager = NetworkManager::new();
        
        assert_eq!(manager.get_state().await, ConnectionState::Disconnected);
        
        manager.connect("127.0.0.1:8080").await.unwrap();
        
        assert_eq!(manager.get_state().await, ConnectionState::Connected);
        assert_eq!(manager.get_peers().await.len(), 1);
        
        manager.disconnect().await;
        assert_eq!(manager.get_state().await, ConnectionState::Disconnected);
    }
}
