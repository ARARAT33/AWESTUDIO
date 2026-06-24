//! AWES+ module - Global Modulated Hub (extension market)

use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum AwesPlusError {
    #[error("Module submission failed: {0}")]
    SubmissionFailed(String),
    #[error("Module not found: {0}")]
    ModuleNotFound(String),
    #[error("Review pending: {0}")]
    ReviewPending(String),
    #[error("Module rejected: {0}")]
    ModuleRejected(String),
}

/// Module submission status
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ModuleStatus {
    PendingReview,
    UnderReview,
    Approved,
    Published,
    Rejected,
    Suspended,
}

/// Extension module definition
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExtensionModule {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author_id: String,
    pub category: String,
    pub status: ModuleStatus,
    pub submitted_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<String>,
    pub download_count: u32,
    pub rating: f32,
    pub code_hash: String,
}

impl ExtensionModule {
    pub fn new(name: &str, description: &str, author_id: &str, category: &str, code: &str) -> Self {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(code.as_bytes());
        
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            version: "1.0.0".to_string(),
            description: description.to_string(),
            author_id: author_id.to_string(),
            category: category.to_string(),
            status: ModuleStatus::PendingReview,
            submitted_at: Utc::now(),
            reviewed_at: None,
            reviewed_by: None,
            download_count: 0,
            rating: 0.0,
            code_hash: hex::encode(hasher.finalize()),
        }
    }
}

/// AWES+ Registry - Global extension market
pub struct AwesPlusRegistry {
    modules: Arc<RwLock<Vec<ExtensionModule>>>,
    pending_queue: Arc<RwLock<Vec<String>>>, // Module IDs pending review
    admin_reviewers: Arc<RwLock<Vec<String>>>,
}

impl AwesPlusRegistry {
    pub fn new() -> Self {
        Self {
            modules: Arc::new(RwLock::new(Vec::new())),
            pending_queue: Arc::new(RwLock::new(Vec::new())),
            admin_reviewers: Arc::new(RwLock::new(vec!["admin".to_string()])),
        }
    }
    
    /// Submit a new module for review
    pub async fn submit_module(
        &self,
        name: &str,
        description: &str,
        author_id: &str,
        category: &str,
        code: &str,
    ) -> Result<String, AwesPlusError> {
        let module = ExtensionModule::new(name, description, author_id, category, code);
        
        log::info!("Module '{}' submitted by {} for review", module.name, author_id);
        
        self.pending_queue.write().await.push(module.id.clone());
        self.modules.write().await.push(module.clone());
        
        Ok(module.id)
    }
    
    /// Get module by ID
    pub async fn get_module(&self, id: &str) -> Option<ExtensionModule> {
        let modules = self.modules.read().await;
        modules.iter().find(|m| m.id == id).cloned()
    }
    
    /// List all published modules
    pub async fn list_published(&self) -> Vec<ExtensionModule> {
        let modules = self.modules.read().await;
        modules.iter()
            .filter(|m| m.status == ModuleStatus::Published)
            .cloned()
            .collect()
    }
    
    /// List modules by category
    pub async fn list_by_category(&self, category: &str) -> Vec<ExtensionModule> {
        let modules = self.modules.read().await;
        modules.iter()
            .filter(|m| m.category == category && m.status == ModuleStatus::Published)
            .cloned()
            .collect()
    }
    
    /// Admin: Review and approve/reject a module
    pub async fn review_module(
        &self,
        module_id: &str,
        reviewer_id: &str,
        approve: bool,
        reason: Option<&str>,
    ) -> Result<(), AwesPlusError> {
        // Verify reviewer is admin
        let reviewers = self.admin_reviewers.read().await;
        if !reviewers.contains(&reviewer_id.to_string()) {
            return Err(AwesPlusError::SubmissionFailed("Not authorized to review".to_string()));
        }
        
        let mut modules = self.modules.write().await;
        if let Some(module) = modules.iter_mut().find(|m| m.id == module_id) {
            module.status = if approve {
                ModuleStatus::Approved
            } else {
                ModuleStatus::Rejected
            };
            module.reviewed_at = Some(Utc::now());
            module.reviewed_by = Some(reviewer_id.to_string());
            
            log::info!(
                "Module '{}' {} by reviewer {}",
                module.name,
                if approve { "approved" } else { "rejected" },
                reviewer_id
            );
            
            // Remove from pending queue
            let mut pending = self.pending_queue.write().await;
            pending.retain(|id| id != module_id);
            
            Ok(())
        } else {
            Err(AwesPlusError::ModuleNotFound(module_id.to_string()))
        }
    }
    
    /// Admin: Publish an approved module
    pub async fn publish_module(&self, module_id: &str) -> Result<(), AwesPlusError> {
        let mut modules = self.modules.write().await;
        if let Some(module) = modules.iter_mut().find(|m| m.id == module_id) {
            if module.status != ModuleStatus::Approved {
                return Err(AwesPlusError::ReviewPending(
                    "Module must be approved before publishing".to_string()
                ));
            }
            module.status = ModuleStatus::Published;
            log::info!("Module '{}' published globally", module.name);
            Ok(())
        } else {
            Err(AwesPlusError::ModuleNotFound(module_id.to_string()))
        }
    }
    
    /// Get pending review count
    pub async fn get_pending_count(&self) -> usize {
        self.pending_queue.read().await.len()
    }
    
    /// Search modules
    pub async fn search(&self, query: &str) -> Vec<ExtensionModule> {
        let modules = self.modules.read().await;
        let query_lower = query.to_lowercase();
        modules.iter()
            .filter(|m| {
                m.status == ModuleStatus::Published &&
                (m.name.to_lowercase().contains(&query_lower) ||
                 m.description.to_lowercase().contains(&query_lower))
            })
            .cloned()
            .collect()
    }
}

impl Default for AwesPlusRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_module_submission() {
        let registry = AwesPlusRegistry::new();
        
        let module_id = registry.submit_module(
            "Test Module",
            "A test extension",
            "author123",
            "utilities",
            "// Test code",
        ).await.unwrap();
        
        assert!(!module_id.is_empty());
        assert_eq!(registry.get_pending_count().await, 1);
    }

    #[tokio::test]
    async fn test_module_review_flow() {
        let registry = AwesPlusRegistry::new();
        
        let module_id = registry.submit_module(
            "Review Test",
            "Testing review process",
            "author456",
            "tools",
            "// Review test code",
        ).await.unwrap();
        
        // Admin reviews and approves
        registry.review_module(&module_id, "admin", true, None).await.unwrap();
        
        let module = registry.get_module(&module_id).await.unwrap();
        assert_eq!(module.status, ModuleStatus::Approved);
        
        // Publish
        registry.publish_module(&module_id).await.unwrap();
        
        let module = registry.get_module(&module_id).await.unwrap();
        assert_eq!(module.status, ModuleStatus::Published);
    }

    #[tokio::test]
    async fn test_search() {
        let registry = AwesPlusRegistry::new();
        
        registry.submit_module("Search Test", "Findable module", "author", "test", "code").await.unwrap();
        registry.submit_module("Other Module", "Different thing", "author", "other", "code").await.unwrap();
        
        // Approve and publish first module
        let modules = registry.modules.read().await;
        let first_id = modules[0].id.clone();
        drop(modules);
        
        registry.review_module(&first_id, "admin", true, None).await.unwrap();
        registry.publish_module(&first_id).await.unwrap();
        
        let results = registry.search("search").await;
        assert_eq!(results.len(), 1);
    }
}
