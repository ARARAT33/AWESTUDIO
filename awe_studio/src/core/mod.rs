//! Core module - Central types, traits, and engine lifecycle management

use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;

/// Core error types for AWE Studio
#[derive(Error, Debug, Clone)]
pub enum CoreError {
    #[error("Engine initialization failed: {0}")]
    InitializationFailed(String),
    #[error("Platform not supported: {0}")]
    PlatformNotSupported(String),
    #[error("Operation denied by admin: {0}")]
    AdminDenied(String),
    #[error("User banned: {0}")]
    UserBanned(String),
    #[error("Internal error: {0}")]
    InternalError(String),
}

/// Target platform enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TargetPlatform {
    Windows,
    Linux,
    Android,
    Web,
}

impl TargetPlatform {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
            Self::Android => "android",
            Self::Web => "web",
        }
    }
}

/// Build mode for compilation targets
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BuildMode {
    CodeBased,      // Traditional code compilation
    NoCode,         // Visual/no-code builder
    Hybrid,         // Combination of both
}

/// Engine configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EngineConfig {
    pub target_platform: TargetPlatform,
    pub build_mode: BuildMode,
    pub enable_ai: bool,
    pub ai_endpoint: Option<String>,
    pub ai_token: Option<String>,
    pub logging_enabled: bool,
    pub admin_server_url: Option<String>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            target_platform: TargetPlatform::Linux,
            build_mode: BuildMode::CodeBased,
            enable_ai: false,
            ai_endpoint: None,
            ai_token: None,
            logging_enabled: true,
            admin_server_url: None,
        }
    }
}

/// Engine state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    Initializing,
    Ready,
    Running,
    Locked,      // Admin lock applied
    Banned,      // User banned
    ShuttingDown,
}

/// Main engine struct - orchestrates all subsystems
pub struct AweEngine {
    pub config: Arc<RwLock<EngineConfig>>,
    pub state: Arc<RwLock<EngineState>>,
    pub user_id: Arc<RwLock<Option<String>>>,
    pub is_admin_locked: Arc<RwLock<bool>>,
}

impl AweEngine {
    /// Create a new engine instance
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(EngineState::Initializing)),
            user_id: Arc::new(RwLock::new(None)),
            is_admin_locked: Arc::new(RwLock::new(false)),
        }
    }

    /// Initialize the engine
    pub async fn initialize(&self) -> Result<(), CoreError> {
        *self.state.write().await = EngineState::Ready;
        log::info!("AWE Engine v0.1 initialized successfully");
        Ok(())
    }

    /// Check if engine is operational
    pub async fn is_operational(&self) -> bool {
        let state = *self.state.read().await;
        let is_locked = *self.is_admin_locked.read().await;
        state == EngineState::Running && !is_locked
    }

    /// Apply admin lock (kill-switch)
    pub async fn apply_admin_lock(&self) {
        *self.is_admin_locked.write().await = true;
        *self.state.write().await = EngineState::Locked;
        log::warn!("Admin lock applied - engine disabled");
    }

    /// Release admin lock
    pub async fn release_admin_lock(&self) {
        *self.is_admin_locked.write().await = false;
        *self.state.write().await = EngineState::Running;
        log::info!("Admin lock released - engine operational");
    }

    /// Set user ID
    pub async fn set_user_id(&self, user_id: String) {
        *self.user_id.write().await = Some(user_id);
    }

    /// Get current state
    pub async fn get_state(&self) -> EngineState {
        *self.state.read().await
    }

    /// Shutdown engine
    pub async fn shutdown(&self) {
        *self.state.write().await = EngineState::ShuttingDown;
        log::info!("AWE Engine shutting down");
    }
}

/// Trait for platform-specific operations
#[async_trait::async_trait]
pub trait PlatformHandler: Send + Sync {
    fn platform(&self) -> TargetPlatform;
    async fn build(&self, source: &str) -> Result<Vec<u8>, CoreError>;
    async fn run(&self, binary: &[u8]) -> Result<i32, CoreError>;
    async fn debug(&self, binary: &[u8], breakpoints: &[usize]) -> Result<(), CoreError>;
}

/// Trait for build tools
#[async_trait::async_trait]
pub trait BuildTool: Send + Sync {
    fn name(&self) -> &'static str;
    fn platform(&self) -> TargetPlatform;
    fn mode(&self) -> BuildMode;
    async fn compile(&self, input: &BuildInput) -> Result<BuildOutput, CoreError>;
}

/// Build input structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildInput {
    pub source: String,
    pub platform: TargetPlatform,
    pub mode: BuildMode,
    pub options: BuildOptions,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BuildOptions {
    pub optimize: bool,
    pub debug_symbols: bool,
    pub output_path: Option<String>,
    pub visual_layout: Option<String>, // For no-code builders
}

/// Build output structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildOutput {
    pub binary: Vec<u8>,
    pub platform: TargetPlatform,
    pub size: usize,
    pub checksum: String,
    pub metadata: BuildMetadata,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BuildMetadata {
    pub build_time: String,
    pub tool_name: String,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

impl BuildOutput {
    pub fn new(platform: TargetPlatform, binary: Vec<u8>, tool_name: &str) -> Self {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&binary);
        let checksum = hex::encode(hasher.finalize());
        
        Self {
            binary,
            platform,
            size: 0,
            checksum,
            metadata: BuildMetadata {
                build_time: chrono::Utc::now().to_rfc3339(),
                tool_name: tool_name.to_string(),
                warnings: vec![],
                errors: vec![],
            },
        }
    }
}
