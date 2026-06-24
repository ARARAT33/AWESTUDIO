//! Logging module - Central admin logging system

use std::sync::Arc;
use tokio::sync::{RwLock, mpsc};
use chrono::{DateTime, Utc};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LoggingError {
    #[error("Failed to send log: {0}")]
    SendError(String),
    #[error("Failed to connect to admin server: {0}")]
    ConnectionError(String),
    #[error("Log storage full")]
    StorageFull,
}

/// Log entry severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
    Audit,
}

/// Central log entry structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub user_id: String,
    pub ip_address: String,
    pub module: String,
    pub action: String,
    pub details: String,
    pub metadata: serde_json::Value,
}

impl LogEntry {
    pub fn new(
        user_id: String,
        ip_address: String,
        module: &str,
        action: &str,
        details: &str,
        level: LogLevel,
    ) -> Self {
        use uuid::Uuid;
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            level,
            user_id,
            ip_address,
            module: module.to_string(),
            action: action.to_string(),
            details: details.to_string(),
            metadata: serde_json::json!({}),
        }
    }
    
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = metadata;
        self
    }
}

/// Log record for transmission to admin server
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LogRecord {
    pub entries: Vec<LogEntry>,
    pub batch_id: String,
    pub sent_at: DateTime<Utc>,
}

/// Central logger for secure admin logging
pub struct CentralLogger {
    sender: mpsc::Sender<LogEntry>,
    entries: Arc<RwLock<Vec<LogEntry>>>,
    user_id: Arc<RwLock<String>>,
    ip_address: Arc<RwLock<String>>,
    admin_url: Arc<RwLock<Option<String>>>,
    is_running: Arc<RwLock<bool>>,
}

impl CentralLogger {
    /// Create a new central logger
    pub fn new(user_id: String, ip_address: String, admin_url: Option<String>) -> Self {
        let (sender, mut receiver) = mpsc::channel::<LogEntry>(1000);
        let entries = Arc::new(RwLock::new(Vec::new()));
        let entries_clone = entries.clone();
        let is_running = Arc::new(RwLock::new(true));
        let is_running_clone = is_running.clone();
        
        // Background log processor
        tokio::spawn(async move {
            while let Some(entry) = receiver.recv().await {
                if !*is_running_clone.read().await {
                    break;
                }
                
                let mut entries = entries_clone.write().await;
                entries.push(entry);
                
                // Keep only last 10000 entries in memory
                if entries.len() > 10000 {
                    entries.remove(0);
                }
            }
        });
        
        Self {
            sender,
            entries,
            user_id: Arc::new(RwLock::new(user_id)),
            ip_address: Arc::new(RwLock::new(ip_address)),
            admin_url: Arc::new(RwLock::new(admin_url)),
            is_running,
        }
    }
    
    /// Log an action
    pub async fn log(
        &self,
        module: &str,
        action: &str,
        details: &str,
        level: LogLevel,
    ) -> Result<(), LoggingError> {
        let user_id = self.user_id.read().await.clone();
        let ip_address = self.ip_address.read().await.clone();
        
        let entry = LogEntry::new(user_id, ip_address, module, action, details, level);
        
        self.sender.send(entry).await
            .map_err(|e| LoggingError::SendError(e.to_string()))?;
        
        Ok(())
    }
    
    /// Log debug message
    pub async fn debug(&self, module: &str, action: &str, details: &str) {
        let _ = self.log(module, action, details, LogLevel::Debug).await;
    }
    
    /// Log info message
    pub async fn info(&self, module: &str, action: &str, details: &str) {
        let _ = self.log(module, action, details, LogLevel::Info).await;
    }
    
    /// Log warning message
    pub async fn warn(&self, module: &str, action: &str, details: &str) {
        let _ = self.log(module, action, details, LogLevel::Warning).await;
    }
    
    /// Log error message
    pub async fn error(&self, module: &str, action: &str, details: &str) {
        let _ = self.log(module, action, details, LogLevel::Error).await;
    }
    
    /// Log audit message (critical for compliance)
    pub async fn audit(&self, module: &str, action: &str, details: &str) {
        let _ = self.log(module, action, details, LogLevel::Audit).await;
    }
    
    /// Get recent log entries
    pub async fn get_recent_entries(&self, count: usize) -> Vec<LogEntry> {
        let entries = self.entries.read().await;
        entries.iter().rev().take(count).cloned().collect()
    }
    
    /// Export logs for admin transmission
    pub async fn export_logs(&self) -> LogRecord {
        use uuid::Uuid;
        let entries = self.entries.read().await.clone();
        LogRecord {
            entries,
            batch_id: Uuid::new_v4().to_string(),
            sent_at: Utc::now(),
        }
    }
    
    /// Send logs to admin server
    pub async fn send_to_admin(&self) -> Result<(), LoggingError> {
        let admin_url = match self.admin_url.read().await.as_ref() {
            Some(url) => url.clone(),
            None => return Err(LoggingError::ConnectionError("No admin URL configured".to_string())),
        };
        
        let log_record = self.export_logs().await;
        
        // In production, use reqwest to send to admin server
        log::info!("Sending {} log entries to admin at {}", 
            log_record.entries.len(), admin_url);
        
        // Simulate sending
        self.entries.write().await.clear();
        
        Ok(())
    }
    
    /// Update user ID
    pub async fn set_user_id(&self, user_id: String) {
        *self.user_id.write().await = user_id;
    }
    
    /// Stop logger
    pub async fn stop(&self) {
        *self.is_running.write().await = false;
    }
}

/// Macro for convenient logging
#[macro_export]
macro_rules! awe_log {
    ($logger:expr, $level:expr, $module:expr, $action:expr, $details:expr) => {
        $logger.log($module, $action, $details, $level).await
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_logger_creation() {
        let logger = CentralLogger::new(
            "test_user".to_string(),
            "127.0.0.1".to_string(),
            None,
        );
        
        assert!(logger.get_recent_entries(0).await.is_empty());
    }

    #[tokio::test]
    async fn test_logging() {
        let logger = CentralLogger::new(
            "test_user".to_string(),
            "127.0.0.1".to_string(),
            None,
        );
        
        logger.info("test_module", "test_action", "test details").await;
        
        let entries = logger.get_recent_entries(1).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].module, "test_module");
        assert_eq!(entries[0].level, LogLevel::Info);
    }

    #[tokio::test]
    async fn test_audit_logging() {
        let logger = CentralLogger::new(
            "test_user".to_string(),
            "127.0.0.1".to_string(),
            None,
        );
        
        logger.audit("security", "login_attempt", "user logged in").await;
        
        let entries = logger.get_recent_entries(1).await;
        assert_eq!(entries[0].level, LogLevel::Audit);
    }
}
