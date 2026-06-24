//! AWE Studio v0.1 - Main entry point

use awe_studio::core::{AweEngine, EngineConfig, TargetPlatform, BuildMode};
use awe_studio::forge::AweForge;
use awe_studio::identity::IdentityManager;
use awe_studio::logging::CentralLogger;
use awe_studio::admin::AdminClient;
use awe_studio::awes_plus::AwesPlusRegistry;
use awe_studio::awes_local::AwesLocalSandbox;
use awe_studio::emulator::MicroEmulator;
use awe_studio::ide::{AweIde, IdeConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();
    
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║           AWE Studio v0.1 - Initializing...               ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    
    // 1. Initialize the core engine
    let config = EngineConfig {
        target_platform: TargetPlatform::Linux,
        build_mode: BuildMode::CodeBased,
        enable_ai: false,
        ai_endpoint: None,
        ai_token: None,
        logging_enabled: true,
        admin_server_url: Some("http://localhost:8080/admin".to_string()),
    };
    
    let engine = AweEngine::new(config);
    engine.initialize().await?;
    println!("✓ Core engine initialized");
    
    // 2. Derive user identity from network
    let identity_manager = IdentityManager::new();
    let identity = identity_manager.derive_identity().await?;
    engine.set_user_id(identity.id().to_string()).await;
    println!("✓ User identity derived: {}", &identity.id()[..16]);
    
    // 3. Initialize central logger
    let logger = CentralLogger::new(
        identity.id().to_string(),
        identity.ipv4.unwrap_or_default(),
        config.admin_server_url.clone(),
    );
    logger.info("startup", "engine_init", "AWE Studio v0.1 starting").await;
    println!("✓ Central logger initialized");
    
    // 4. Initialize admin client
    let admin_client = AdminClient::default();
    println!("✓ Admin client initialized");
    
    // 5. Initialize AweForge with all 8 build tools
    let forge = AweForge::new();
    forge.initialize_builtin_tools().await;
    let stats = forge.get_stats().await;
    println!("✓ AweForge initialized with {} tools:", stats.total_tools);
    println!("  - Windows: {} tools ({} code, {} no-code)", 
        stats.windows_tools, stats.code_based_tools / 4, stats.no_code_tools / 4);
    println!("  - Linux: {} tools", stats.linux_tools);
    println!("  - Android: {} tools", stats.android_tools);
    println!("  - Web: {} tools", stats.web_tools);
    
    // 6. Initialize IDE
    let ide_config = IdeConfig::default();
    let ide = AweIde::new(ide_config);
    println!("✓ AWE-IDE initialized with auto-fix capability");
    
    // 7. Initialize AWES+ Registry (public extension market)
    let awes_plus = AwesPlusRegistry::new();
    println!("✓ AWES+ Registry initialized (pending review queue: {})", 
        awes_plus.get_pending_count().await);
    
    // 8. Initialize AWESLocal (private sandbox)
    let awes_local = AwesLocalSandbox::new(identity.id());
    println!("✓ AWESLocal Sandbox initialized for private development");
    
    // 9. Initialize Micro-Emulator
    let emulator = MicroEmulator::new();
    println!("✓ Micro-Emulator initialized for local testing");
    
    // Demo: Quick build test
    println!("\n--- Demo: Building for Linux ---");
    let source = r#"fn main() {
    println!("Hello from AWE Studio!");
}"#;
    
    match forge.quick_build(source, TargetPlatform::Linux).await {
        Ok(output) => {
            println!("✓ Build successful!");
            println!("  Platform: {:?}", output.platform);
            println!("  Size: {} bytes", output.size);
            println!("  Tool: {}", output.metadata.tool_name);
        }
        Err(e) => {
            println!("✗ Build failed: {}", e);
        }
    }
    
    // Demo: Auto-fix test
    println!("\n--- Demo: AST Auto-Fix ---");
    ide.set_content("fn main() {\n    println!(\"Test\")\n}").await;
    match ide.auto_fix().await {
        Ok(result) => {
            println!("✓ Auto-fix completed");
            println!("  Fixes applied: {}", result.fixes_applied.len());
        }
        Err(e) => {
            println!("✗ Auto-fix failed: {}", e);
        }
    }
    
    // Demo: Emulator test
    println!("\n--- Demo: Micro-Emulator ---");
    let binary_id = emulator.register_binary(
        awe_studio::emulator::EmulatedPlatform::LinuxELF,
        b"\x7fELF\x02\x01\x01"
    ).await?;
    
    match emulator.run(&binary_id).await {
        Ok(result) => {
            println!("✓ Emulation completed");
            println!("  Output: {}", result.output);
            println!("  Time: {}ms", result.execution_time_ms);
        }
        Err(e) => {
            println!("✗ Emulation failed: {}", e);
        }
    }
    
    // Log completion
    logger.info("startup", "complete", "AWE Studio v0.1 ready").await;
    
    println!("\n╔═══════════════════════════════════════════════════════════╗");
    println!("║         AWE Studio v0.1 Ready for Development!          ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    
    // Keep engine running state
    *engine.state.write().await = awe_studio::core::EngineState::Running;
    
    Ok(())
}
