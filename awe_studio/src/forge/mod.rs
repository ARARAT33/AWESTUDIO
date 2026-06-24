//! Forge module - AweForge multi-platform engine orchestrator

use crate::core::*;
use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ForgeError {
    #[error("Tool not found for platform: {0}")]
    ToolNotFound(String),
    #[error("Build failed: {0}")]
    BuildFailed(String),
    #[error("Platform not initialized: {0}")]
    PlatformNotInitialized(String),
}

/// Main AweForge orchestrator that manages all platform build tools
pub struct AweForge {
    name: &'static str,
    tools: Arc<RwLock<Vec<Arc<dyn BuildTool>>>>,
    active_platform: Arc<RwLock<Option<TargetPlatform>>>,
}

impl AweForge {
    /// Create a new AweForge instance
    pub fn new() -> Self {
        Self {
            name: "AweForge",
            tools: Arc::new(RwLock::new(Vec::new())),
            active_platform: Arc::new(RwLock::new(None)),
        }
    }
    
    /// Register a build tool
    pub async fn register_tool(&self, tool: Arc<dyn BuildTool>) {
        self.tools.write().await.push(tool);
        log::info!("Registered tool: {} for {:?}", tool.name(), tool.platform());
    }
    
    /// Initialize all built-in tools for all platforms
    pub async fn initialize_builtin_tools(&self) {
        // Windows tools
        let win_compiler = Arc::new(crate::windows::AweWinCompiler::new());
        let win_visual = Arc::new(crate::windows::AweWinVisualAppBuilder::new());
        self.register_tool(win_compiler).await;
        self.register_tool(win_visual).await;
        
        // Linux tools
        let linux_elf = Arc::new(crate::linux::AweLinuxElfForge::new());
        let linux_tui = Arc::new(crate::linux::AweLinuxTuiBuilder::new());
        self.register_tool(linux_elf).await;
        self.register_tool(linux_tui).await;
        
        // Android tools
        let android_apk = Arc::new(crate::android::AweAndroidApkPacker::new());
        let android_ui = Arc::new(crate::android::AweAndroidUiForge::new());
        self.register_tool(android_apk).await;
        self.register_tool(android_ui).await;
        
        // Web tools
        let web_wasm = Arc::new(crate::web::AweWebWasmPacker::new());
        let web_wp = Arc::new(crate::web::AweWordPressVisualBlock::new());
        self.register_tool(web_wasm).await;
        self.register_tool(web_wp).await;
        
        log::info!("All 8 built-in tools registered");
    }
    
    /// Set active platform
    pub async fn set_platform(&self, platform: TargetPlatform) {
        *self.active_platform.write().await = Some(platform);
        log::info!("Active platform set to: {:?}", platform);
    }
    
    /// Get available tools for a platform
    pub async fn get_tools_for_platform(&self, platform: TargetPlatform) -> Vec<Arc<dyn BuildTool>> {
        let tools = self.tools.read().await;
        tools.iter()
            .filter(|t| t.platform() == platform)
            .cloned()
            .collect()
    }
    
    /// Build using specified tool
    pub async fn build(&self, input: &BuildInput) -> Result<BuildOutput, ForgeError> {
        let tools = self.tools.read().await;
        
        // Find matching tool
        let tool = tools.iter()
            .find(|t| t.platform() == input.platform && t.mode() == input.mode)
            .ok_or_else(|| ForgeError::ToolNotFound(
                format!("No tool found for {:?} in {:?} mode", input.platform, input.mode)
            ))?;
        
        log::info!("Using tool: {} for build", tool.name());
        
        tool.compile(input).await
            .map_err(|e| ForgeError::BuildFailed(e.to_string()))
    }
    
    /// Quick build with defaults
    pub async fn quick_build(&self, source: &str, platform: TargetPlatform) -> Result<BuildOutput, ForgeError> {
        let input = BuildInput {
            source: source.to_string(),
            platform,
            mode: BuildMode::CodeBased,
            options: BuildOptions::default(),
        };
        self.build(&input).await
    }
    
    /// List all registered tools
    pub async fn list_tools(&self) -> Vec<ToolInfo> {
        let tools = self.tools.read().await;
        tools.iter().map(|t| ToolInfo {
            name: t.name().to_string(),
            platform: t.platform(),
            mode: t.mode(),
        }).collect()
    }
    
    /// Get statistics
    pub async fn get_stats(&self) -> ForgeStats {
        let tools = self.tools.read().await;
        let mut stats = ForgeStats::default();
        
        for tool in tools.iter() {
            match tool.platform() {
                TargetPlatform::Windows => stats.windows_tools += 1,
                TargetPlatform::Linux => stats.linux_tools += 1,
                TargetPlatform::Android => stats.android_tools += 1,
                TargetPlatform::Web => stats.web_tools += 1,
            }
            
            match tool.mode() {
                BuildMode::CodeBased => stats.code_based_tools += 1,
                BuildMode::NoCode => stats.no_code_tools += 1,
                BuildMode::Hybrid => stats.hybrid_tools += 1,
            }
        }
        
        stats.total_tools = tools.len();
        stats
    }
}

impl Default for AweForge {
    fn default() -> Self {
        Self::new()
    }
}

/// Tool information structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub platform: TargetPlatform,
    pub mode: BuildMode,
}

/// Forge statistics
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ForgeStats {
    pub total_tools: usize,
    pub windows_tools: usize,
    pub linux_tools: usize,
    pub android_tools: usize,
    pub web_tools: usize,
    pub code_based_tools: usize,
    pub no_code_tools: usize,
    pub hybrid_tools: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_forge_initialization() {
        let forge = AweForge::new();
        forge.initialize_builtin_tools().await;
        
        let stats = forge.get_stats().await;
        assert_eq!(stats.total_tools, 8);
        assert_eq!(stats.windows_tools, 2);
        assert_eq!(stats.linux_tools, 2);
        assert_eq!(stats.android_tools, 2);
        assert_eq!(stats.web_tools, 2);
    }

    #[tokio::test]
    async fn test_forge_quick_build() {
        let forge = AweForge::new();
        forge.initialize_builtin_tools().await;
        
        let output = forge.quick_build(
            "fn main() { println!(\"Test\"); }",
            TargetPlatform::Linux
        ).await.unwrap();
        
        assert_eq!(output.platform, TargetPlatform::Linux);
    }

    #[tokio::test]
    async fn test_list_tools() {
        let forge = AweForge::new();
        forge.initialize_builtin_tools().await;
        
        let tools = forge.list_tools().await;
        assert_eq!(tools.len(), 8);
        
        // Verify we have both modes for each platform
        let windows_tools: Vec<_> = tools.iter()
            .filter(|t| t.platform == TargetPlatform::Windows)
            .collect();
        assert_eq!(windows_tools.len(), 2);
    }
}
