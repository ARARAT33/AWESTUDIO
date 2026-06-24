//! Utils module - Common utilities

use std::sync::Arc;
use tokio::sync::RwLock;

/// Async-safe counter for thread-safe counting
pub struct AsyncCounter {
    value: Arc<RwLock<u64>>,
}

impl AsyncCounter {
    pub fn new() -> Self {
        Self {
            value: Arc::new(RwLock::new(0)),
        }
    }
    
    pub async fn increment(&self) -> u64 {
        let mut val = self.value.write().await;
        *val += 1;
        *val
    }
    
    pub async fn get(&self) -> u64 {
        *self.value.read().await
    }
    
    pub async fn reset(&self) {
        *self.value.write().await = 0;
    }
}

impl Default for AsyncCounter {
    fn default() -> Self {
        Self::new()
    }
}

/// Time utilities
pub mod time {
    use chrono::{DateTime, Utc};
    
    /// Get current UTC timestamp
    pub fn now() -> DateTime<Utc> {
        Utc::now()
    }
    
    /// Format timestamp as RFC3339
    pub fn format_rfc3339(dt: &DateTime<Utc>) -> String {
        dt.to_rfc3339()
    }
}

/// Hash utilities
pub mod hash {
    use sha2::{Sha256, Digest};
    
    /// Compute SHA256 hash of data
    pub fn sha256(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hex::encode(hasher.finalize())
    }
    
    /// Compute hash of string
    pub fn hash_string(s: &str) -> String {
        sha256(s.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_async_counter() {
        let counter = AsyncCounter::new();
        
        assert_eq!(counter.get().await, 0);
        
        counter.increment().await;
        assert_eq!(counter.get().await, 1);
        
        counter.increment().await;
        counter.increment().await;
        assert_eq!(counter.get().await, 3);
        
        counter.reset().await;
        assert_eq!(counter.get().await, 0);
    }

    #[test]
    fn test_hash() {
        let hash = hash::hash_string("test");
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64); // SHA256 hex is 64 chars
        
        // Same input should produce same hash
        assert_eq!(hash, hash::hash_string("test"));
    }
}
