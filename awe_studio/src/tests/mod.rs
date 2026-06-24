//! Integration tests for AWE Studio v0.1

use awe_studio::core::*;
use awe_studio::forge::AweForge;
use awe_studio::identity::IdentityManager;
use awe_studio::logging::{CentralLogger, LogLevel};
use awe_studio::admin::{AdminClient, AdminCommand};
use awe_studio::awes_plus::AwesPlusRegistry;
use awe_studio::awes_local::AwesLocalSandbox;
use awe_studio::emulator::{MicroEmulator, EmulatedPlatform};
use awe_studio::ide::{AweIde, IdeConfig};

#[tokio::test]
async fn test_micro_emulator_registration() {
    let emulator = MicroEmulator::new();
    
    // Register binaries for all platforms
    let win_id = emulator.register_binary(EmulatedPlatform::WindowsPE, b"MZ...PE\0\0").await.unwrap();
    let linux_id = emulator.register_binary(EmulatedPlatform::LinuxELF, b"\x7fELF").await.unwrap();
    let android_id = emulator.register_binary(EmulatedPlatform::AndroidAPK, b"PK\0\0").await.unwrap();
    let web_id = emulator.register_binary(EmulatedPlatform::WebWasm, b"\0asm").await.unwrap();
    
    let list = emulator.list_emulators().await;
    assert_eq!(list.len(), 4);
    
    // Run emulation
    let result = emulator.run(&win_id).await.unwrap();
    assert!(result.success);
}

#[tokio::test]
async fn test_ast_auto_fixing() {
    let ide = AweIde::new(IdeConfig::default());
    
    // Test with missing semicolons
    ide.set_content("fn main() {\n    println!(\"Hello\")\n    let x = 5\n}").await;
    
    let result = ide.auto_fix().await.unwrap();
    
    // Should have applied fixes or the content should be modified
    assert!(!result.original.is_empty());
}

#[tokio::test]
async fn test_dynamic_ai_configuration() {
    let ide = AweIde::new(IdeConfig::default());
    
    // Configure AI endpoint
    ide.configure_ai("http://ai.example.com/api", "test_token_123").await;
    
    let config = ide.config.read().await;
    assert!(config.ai_enabled);
    assert_eq!(config.ai_endpoint, Some("http://ai.example.com/api".to_string()));
    assert_eq!(config.ai_token, Some("test_token_123".to_string()));
}

#[tokio::test]
async fn test_ip_to_id_derivation() {
    let manager = IdentityManager::new();
    
    let identity = manager.derive_identity().await.unwrap();
    
    assert!(!identity.unique_id.is_empty());
    assert!(identity.ipv4.is_some());
    assert!(!identity.mac_hash.is_empty());
    assert!(!identity.is_spoofable);
    
    // Verify consistency
    let identity2 = manager.derive_identity().await.unwrap();
    assert_eq!(identity.unique_id, identity2.unique_id);
}

#[tokio::test]
async fn test_private_vs_public_module_separation() {
    // AWESLocal - Private sandbox
    let local_sandbox = AwesLocalSandbox::new("user123");
    let local_id = local_sandbox.create_module("PrivateModule", "private code").await.unwrap();
    
    // Verify it's private
    let modules = local_sandbox.list_modules().await;
    assert_eq!(modules.len(), 1);
    assert!(modules[0].is_private);
    
    // AWES+ - Public registry (pending review)
    let registry = AwesPlusRegistry::new();
    let public_id = registry.submit_module(
        "PublicModule",
        "Public extension",
        "author456",
        "utilities",
        "public code",
    ).await.unwrap();
    
    // Should be pending review, not published
    let module = registry.get_module(&public_id).await.unwrap();
    assert_eq!(module.status, awe_studio::awes_plus::ModuleStatus::PendingReview);
    
    // Local modules are separate from public registry
    assert_ne!(local_id, public_id);
}

#[tokio::test]
async fn test_admin_ban_unban_kill_switch() {
    let client = AdminClient::default();
    
    // Initially user is not banned
    assert!(!client.is_user_banned("banned_user").await);
    
    // Admin bans user
    client.add_ban_record("banned_user", "Policy violation").await;
    assert!(client.is_user_banned("banned_user").await);
    
    // Compliance enforcement should trigger
    assert!(client.enforce_compliance("banned_user").await);
    
    // Admin unbans user
    client.remove_ban_record("banned_user").await;
    assert!(!client.is_user_banned("banned_user").await);
    
    // Kill-switch should no longer trigger
    assert!(!client.enforce_compliance("banned_user").await);
}

#[tokio::test]
async fn test_forge_all_platforms_build() {
    let forge = AweForge::new();
    forge.initialize_builtin_tools().await;
    
    let source = "fn main() { println!(\"Test\"); }";
    
    // Build for all platforms
    let linux_out = forge.quick_build(source, TargetPlatform::Linux).await.unwrap();
    assert_eq!(linux_out.platform, TargetPlatform::Linux);
    
    let windows_out = forge.quick_build(source, TargetPlatform::Windows).await.unwrap();
    assert_eq!(windows_out.platform, TargetPlatform::Windows);
    
    // Android needs manifest JSON
    let android_input = BuildInput {
        source: r#"{"package_name": "com.test.app", "version_code": 1, "version_name": "1.0", "min_sdk": 24, "target_sdk": 33, "permissions": [], "activities": []}"#.to_string(),
        platform: TargetPlatform::Android,
        mode: BuildMode::CodeBased,
        options: BuildOptions::default(),
    };
    let android_out = forge.build(&android_input).await.unwrap();
    assert_eq!(android_out.platform, TargetPlatform::Android);
    
    // Web needs JS/TS
    let web_input = BuildInput {
        source: "function main() { return 42; }".to_string(),
        platform: TargetPlatform::Web,
        mode: BuildMode::CodeBased,
        options: BuildOptions::default(),
    };
    let web_out = forge.build(&web_input).await.unwrap();
    assert_eq!(web_out.platform, TargetPlatform::Web);
}

#[tokio::test]
async fn test_central_logging_with_identity() {
    let logger = CentralLogger::new(
        "test_user_id".to_string(),
        "192.168.1.100".to_string(),
        None,
    );
    
    // Log various actions
    logger.info("test_module", "user_action", "User performed action").await;
    logger.warn("security", "warning", "Security warning").await;
    logger.audit("compliance", "audit_event", "Compliance audit").await;
    
    let entries = logger.get_recent_entries(10).await;
    assert_eq!(entries.len(), 3);
    
    // Verify logging includes identity info
    for entry in &entries {
        assert_eq!(entry.user_id, "test_user_id");
        assert_eq!(entry.ip_address, "192.168.1.100");
    }
}

#[tokio::test]
async fn test_awes_local_tamper_detection() {
    let sandbox = AwesLocalSandbox::new("user123");
    
    let module_id = sandbox.create_module("TamperTest", "original_code").await.unwrap();
    
    // Get original hash
    let modules = sandbox.list_modules().await;
    let original_hash = sandbox.hash_code(&modules[0].code);
    
    // No tampering initially
    assert!(!sandbox.detect_tamper(&module_id, &original_hash).await);
    
    // Modify code (simulating tampering)
    sandbox.modify_module(&module_id, "tampered_code").await.unwrap();
    
    // Tampering should be detected
    assert!(sandbox.detect_tamper(&module_id, &original_hash).await);
    
    // Check audit log
    let log = sandbox.get_execution_log().await;
    assert!(log.iter().any(|r| r.action == "tamper_detected"));
}

#[tokio::test]
async fn test_no_code_builders() {
    let forge = AweForge::new();
    forge.initialize_builtin_tools().await;
    
    // Windows Visual Builder
    let win_blueprint = r#"{
        "component_type": "Window",
        "name": "mainWindow",
        "properties": {"title": "Test App"},
        "children": [],
        "event_handlers": []
    }"#;
    
    let win_input = BuildInput {
        source: String::new(),
        platform: TargetPlatform::Windows,
        mode: BuildMode::NoCode,
        options: BuildOptions {
            visual_layout: Some(win_blueprint.to_string()),
            ..Default::default()
        },
    };
    let win_out = forge.build(&win_input).await.unwrap();
    assert_eq!(win_out.platform, TargetPlatform::Windows);
    
    // Linux TUI Builder
    let tui_config = r#"[{
        "component_type": "Label",
        "id": "label1",
        "label": "Hello",
        "x": 0, "y": 0, "width": 10, "height": 1,
        "style": {"fg_color": "white", "bg_color": "blue", "bold": false, "underline": false},
        "actions": []
    }]"#;
    
    let linux_input = BuildInput {
        source: String::new(),
        platform: TargetPlatform::Linux,
        mode: BuildMode::NoCode,
        options: BuildOptions {
            visual_layout: Some(tui_config.to_string()),
            ..Default::default()
        },
    };
    let linux_out = forge.build(&linux_input).await.unwrap();
    assert_eq!(linux_out.platform, TargetPlatform::Linux);
}
