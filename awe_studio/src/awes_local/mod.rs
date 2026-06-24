//! AWESLocal module - Private local sandboxing environment

use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum AwesLocalError {
    #[error("Sandbox operation failed: {0}")]
    SandboxFailed(String),
    #[error("Module not found: {0}")]
    ModuleNotFound(String),
    #[error("Export failed: {0}")]
    ExportFailed(String),
    #[error("Tamper detected: {0}")]
    TamperDetected(String),
}

/// Local module in private sandbox
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LocalModule {
    pub id: String,
    pub name: String,
    pub code: String,
    pub config: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub is_private: bool,
    pub export_count: u32,
}

impl LocalModule {
    pub fn new(name: &str, code: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            code: code.to_string(),
            config: serde_json::json!({}),
            created_at: Utc::now(),
            modified_at: Utc::now(),
            is_private: true,
            export_count: 0,
        }
    }
}

/// Sandboxed execution result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SandboxResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
    pub execution_time_ms: u64,
    pub memory_used_bytes: usize,
}

/// AWESLocal - Private local sandbox for experimentation
pub struct AwesLocalSandbox {
    modules: Arc<RwLock<Vec<LocalModule>>>,
    execution_log: Arc<RwLock<Vec<ExecutionRecord>>>,
    user_id: Arc<RwLock<String>>,
}

/// Execution record for audit logging
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExecutionRecord {
    pub id: String,
    pub module_id: String,
    pub user_id: String,
    pub action: String,
    pub timestamp: DateTime<Utc>,
    pub result: String,
    pub was_logged: bool,
}

impl AwesLocalSandbox {
    pub fn new(user_id: &str) -> Self {
        Self {
            modules: Arc::new(RwLock::new(Vec::new())),
            execution_log: Arc::new(RwLock::new(Vec::new())),
            user_id: Arc::new(RwLock::new(user_id.to_string())),
        }
    }
    
    /// Create a new local module
    pub async fn create_module(&self, name: &str, code: &str) -> Result<String, AwesLocalError> {
        let module = LocalModule::new(name, code);
        let module_id = module.id.clone();
        
        self.log_action(&module_id, "create", "Module created").await;
        self.modules.write().await.push(module);
        
        log::info!("Created local module '{}' with ID {}", name, module_id);
        Ok(module_id)
    }
    
    /// Modify an existing module (intercepted and logged)
    pub async fn modify_module(&self, module_id: &str, new_code: &str) -> Result<(), AwesLocalError> {
        let mut modules = self.modules.write().await;
        
        if let Some(module) = modules.iter_mut().find(|m| m.id == module_id) {
            let old_hash = self.hash_code(&module.code);
            let new_hash = self.hash_code(new_code);
            
            // Log the modification attempt
            self.log_action(
                module_id,
                "modify",
                &format!("Code changed from {} to {}", 
                    &old_hash[..8], &new_hash[..8])
            ).await;
            
            module.code = new_code.to_string();
            module.modified_at = Utc::now();
            
            log::info!("Modified module {}", module_id);
            Ok(())
        } else {
            Err(AwesLocalError::ModuleNotFound(module_id.to_string()))
        }
    }
    
    /// Delete a module
    pub async fn delete_module(&self, module_id: &str) -> Result<(), AwesLocalError> {
        self.log_action(module_id, "delete", "Module deleted").await;
        
        let mut modules = self.modules.write().await;
        let initial_len = modules.len();
        modules.retain(|m| m.id != module_id);
        
        if modules.len() < initial_len {
            log::info!("Deleted module {}", module_id);
            Ok(())
        } else {
            Err(AwesLocalError::ModuleNotFound(module_id.to_string()))
        }
    }
    
    /// Execute code in sandbox (intercepted and audited)
    pub async fn execute_sandbox(&self, module_id: &str) -> Result<SandboxResult, AwesLocalError> {
        let modules = self.modules.read().await;
        let module = modules.iter()
            .find(|m| m.id == module_id)
            .ok_or_else(|| AwesLocalError::ModuleNotFound(module_id.to_string()))?;
        
        // Intercept and log execution attempt
        self.log_action(
            module_id,
            "execute",
            &format!("Executing {} bytes of code", module.code.len())
        ).await;
        
        // Simulate sandboxed execution
        let start = std::time::Instant::now();
        
        // In production, use actual sandboxing (e.g., wasmtime, firecracker)
        let result = SandboxResult {
            success: true,
            output: format!("Executed module '{}'", module.name),
            error: None,
            execution_time_ms: start.elapsed().as_millis() as u64,
            memory_used_bytes: module.code.len() * 2,
        };
        
        log::info!("Sandbox execution completed for module {}", module_id);
        Ok(result)
    }
    
    /// Export module for publishing (converts from private to potentially public)
    pub async fn export_module(&self, module_id: &str) -> Result<ExportPackage, AwesLocalError> {
        let mut modules = self.modules.write().await;
        
        if let Some(module) = modules.iter_mut().find(|m| m.id == module_id) {
            self.log_action(module_id, "export", "Module exported for publishing").await;
            
            module.export_count += 1;
            
            let package = ExportPackage {
                module_id: module.id.clone(),
                name: module.name.clone(),
                code: module.code.clone(),
                config: module.config.clone(),
                exported_at: Utc::now(),
                export_signature: self.generate_export_signature(&module),
            };
            
            log::info!("Exported module {} for publishing", module_id);
            Ok(package)
        } else {
            Err(AwesLocalError::ModuleNotFound(module_id.to_string()))
        }
    }
    
    /// Import a module into the sandbox
    pub async fn import_module(&self, package: ExportPackage) -> Result<String, AwesLocalError> {
        let module = LocalModule {
            id: Uuid::new_v4().to_string(),
            name: package.name,
            code: package.code,
            config: package.config,
            created_at: Utc::now(),
            modified_at: Utc::now(),
            is_private: true,
            export_count: 0,
        };
        
        let module_id = module.id.clone();
        self.log_action(&module_id, "import", "Module imported").await;
        self.modules.write().await.push(module);
        
        Ok(module_id)
    }
    
    /// Get all local modules
    pub async fn list_modules(&self) -> Vec<LocalModule> {
        self.modules.read().await.clone()
    }
    
    /// Get execution log for auditing
    pub async fn get_execution_log(&self) -> Vec<ExecutionRecord> {
        self.execution_log.read().await.clone()
    }
    
    /// Detect tampering attempts
    pub async fn detect_tamper(&self, module_id: &str, expected_hash: &str) -> bool {
        let modules = self.modules.read().await;
        if let Some(module) = modules.iter().find(|m| m.id == module_id) {
            let current_hash = self.hash_code(&module.code);
            if current_hash != expected_hash {
                self.log_action(
                    module_id,
                    "tamper_detected",
                    &format!("Hash mismatch: expected {}, got {}", expected_hash, current_hash)
                ).await;
                return true;
            }
        }
        false
    }
    
    // Helper methods
    
    async fn log_action(&self, module_id: &str, action: &str, result: &str) {
        let record = ExecutionRecord {
            id: Uuid::new_v4().to_string(),
            module_id: module_id.to_string(),
            user_id: self.user_id.read().await.clone(),
            action: action.to_string(),
            timestamp: Utc::now(),
            result: result.to_string(),
            was_logged: true,
        };
        
        self.execution_log.write().await.push(record);
    }
    
    fn hash_code(&self, code: &str) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(code.as_bytes());
        hex::encode(hasher.finalize())
    }
    
    fn generate_export_signature(&self, module: &LocalModule) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(module.id.as_bytes());
        hasher.update(module.code.as_bytes());
        hasher.update(self.user_id.read().await.as_bytes());
        hex::encode(hasher.finalize())
    }
}

/// Export package for sharing/publishing
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExportPackage {
    pub module_id: String,
    pub name: String,
    pub code: String,
    pub config: serde_json::Value,
    pub exported_at: DateTime<Utc>,
    pub export_signature: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_module() {
        let sandbox = AwesLocalSandbox::new("test_user");
        
        let module_id = sandbox.create_module("Test", "fn main() {}").await.unwrap();
        assert!(!module_id.is_empty());
        
        let modules = sandbox.list_modules().await;
        assert_eq!(modules.len(), 1);
    }

    #[tokio::test]
    async fn test_modify_and_audit() {
        let sandbox = AwesLocalSandbox::new("test_user");
        
        let module_id = sandbox.create_module("ModTest", "original code").await.unwrap();
        
        sandbox.modify_module(&module_id, "modified code").await.unwrap();
        
        let log = sandbox.get_execution_log().await;
        assert!(log.iter().any(|r| r.action == "modify"));
    }

    #[tokio::test]
    async fn test_sandbox_execution() {
        let sandbox = AwesLocalSandbox::new("test_user");
        
        let module_id = sandbox.create_module("ExecTest", "println!(\"Hello\")").await.unwrap();
        
        let result = sandbox.execute_sandbox(&module_id).await.unwrap();
        assert!(result.success);
        assert!(result.output.contains("ExecTest"));
    }

    #[tokio::test]
    async fn test_export_import() {
        let sandbox = AwesLocalSandbox::new("test_user");
        
        let module_id = sandbox.create_module("ExportTest", "export me").await.unwrap();
        
        let package = sandbox.export_module(&module_id).await.unwrap();
        assert_eq!(package.name, "ExportTest");
        
        // Import into same sandbox (simulating another user)
        let imported_id = sandbox.import_module(package).await.unwrap();
        assert!(!imported_id.is_empty());
    }

    #[tokio::test]
    async fn test_tamper_detection() {
        let sandbox = AwesLocalSandbox::new("test_user");
        
        let module_id = sandbox.create_module("TamperTest", "original").await.unwrap();
        
        let modules = sandbox.list_modules().await;
        let original_hash = sandbox.hash_code(&modules[0].code);
        
        // No tampering yet
        assert!(!sandbox.detect_tamper(&module_id, &original_hash).await);
        
        // Modify the code
        sandbox.modify_module(&module_id, "tampered").await.unwrap();
        
        // Now tampering should be detected
        assert!(sandbox.detect_tamper(&module_id, &original_hash).await);
    }
}
