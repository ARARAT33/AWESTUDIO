# AWE Studio v0.1 - Cross-Platform Desktop Engine

A production-grade Rust engine for ultra-high performance development targeting Windows, Linux, Android, and Web platforms with 0ms UI lag using asynchronous multi-threading.

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                        AWE Studio v0.1                               │
├─────────────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌────────────┐ │
│  │   Core      │  │    IDE      │  │   Forge     │  │  Emulator  │ │
│  │   Engine    │  │   (AutoFix) │  │  (8 Tools)  │  │  (Micro)   │ │
│  └─────────────┘  └─────────────┘  └─────────────┘  └────────────┘ │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐  ┌────────────┐ │
│  │  Identity   │  │   Logging   │  │   Admin     │  │  Network   │ │
│  │  Manager    │  │  (Central)  │  │  (Kill-Sw)  │  │  Manager   │ │
│  └─────────────┘  └─────────────┘  └─────────────┘  └────────────┘ │
│  ┌─────────────────────────────┐  ┌───────────────────────────────┐│
│  │      AWES+ (Public)         │  │    AWESLocal (Private)        ││
│  │   Extension Registry        │  │    Sandbox Environment        ││
│  └─────────────────────────────┘  └───────────────────────────────┘│
└─────────────────────────────────────────────────────────────────────┘
```

## Module Structure

### 1. Core Engine (`src/core/`)
- `AweEngine`: Main orchestrator with lifecycle management
- `EngineConfig`: Configuration for target platform and build mode
- `BuildTool` trait: Interface for all build tools
- Thread-safe state management with `Arc<RwLock<>>`

### 2. Multi-Platform Build Engine - AweForge (`src/forge/`)

**8 Build Tools (2 per platform):**

#### Windows
| Tool | Type | Description |
|------|------|-------------|
| `AweWinCompiler` | Code-Based | Static analysis + PE binary generation |
| `AweWinVisualAppBuilder` | No-Code | Drag-and-drop visual layout compiler |

#### Linux
| Tool | Type | Description |
|------|------|-------------|
| `AweLinuxElfForge` | Code-Based | ELF binary generator with optimization profiles |
| `AweLinuxTuiBuilder` | No-Code | TUI configurator for CLI/desktop apps |

#### Android
| Tool | Type | Description |
|------|------|-------------|
| `AweAndroidApkPacker` | Code-Based | Manifest + source to APK package |
| `AweAndroidUiForge` | No-Code | Visual screen editor for mobile viewports |

#### Web/WordPress
| Tool | Type | Description |
|------|------|-------------|
| `AweWebWasmPacker` | Code-Based | Front-end code to WebAssembly transpiler |
| `AweWordPressVisualBlock` | No-Code | Visual Gutenberg block editor |

### 3. AWE-IDE Core (`src/ide/`)
- **Deterministic Auto-Fix**: AST pattern matching for instant bug correction
  - Missing semicolons detection
  - C-style to Rust-style type casting conversion
  - Layout/indentation fixes
- **AI API Gateway**: Flexible configuration for any AI provider
  - User-configurable endpoints
  - Token-based authentication
  - Intent-based code modifications

### 4. Network Identity (`src/identity/`)
- Automatic IPv4/IPv6 extraction
- Cryptographic User ID derivation (SHA256-based)
- Non-spoofable identity matrix
- MAC address hashing for uniqueness

### 5. Central Logging (`src/logging/`)
- Secure admin logging under user ID/IP matrix
- Background logging loop with async channels
- Log levels: Debug, Info, Warning, Error, Critical, Audit
- Batch export for admin transmission

### 6. AWES+ Registry (`src/awes_plus/`)
- Global extension market framework
- Module submission → Pending Review → Admin Verification → Published
- Category-based organization
- Search functionality

### 7. AWESLocal (`src/awes_local/`)
- Private local sandbox for experimentation
- Full CRUD operations on modules
- All actions intercepted, logged, and audited
- Export capability for publishing to AWES+
- Tamper detection with hash verification

### 8. Admin Control (`src/admin/`)
- Remote ban/unban commands
- IP-based revocation (IPv4/IPv6)
- **Compliance Kill-Switch**: Immediate engine lock on banned status
- Anti-tamper capture sequence
- Admin command channel

### 9. Micro-Emulator (`src/emulator/`)
- Lightweight system-level emulation
- Platform-specific binary execution:
  - Windows PE emulation
  - Linux ELF emulation
  - Android APK emulation
  - Web WASM emulation
- Breakpoint debugging support

## Key Features

### Zero UI Lag Architecture
- Async/await throughout with Tokio runtime
- `Arc<RwLock<T>>` for lock-free reads where possible
- Background task processing with channels
- Non-blocking I/O operations

### Security & Compliance
- All operations logged with user identity
- Tamper detection and automatic alerting
- Admin-controlled kill-switch
- Cryptographic identity derivation

### Production-Grade Code
- 100% safe Rust (no `unsafe` blocks)
- Comprehensive error handling with `thiserror`
- Extensive test coverage
- Clean abstractions and traits

## Building

```bash
cd awe_studio
cargo build --release
cargo test
```

## Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_admin_ban_unban_kill_switch

# Run with output
cargo test -- --nocapture
```

## Test Coverage

The test suite verifies:
- ✅ Micro-emulator registration and execution
- ✅ AST auto-fixing functionality
- ✅ Dynamic AI API configuration
- ✅ IP-to-ID derivation consistency
- ✅ Private vs public module separation
- ✅ Admin ban/unban kill-switch logic
- ✅ All 8 build tools across 4 platforms
- ✅ Central logging with identity tracking
- ✅ Tamper detection in AWESLocal
- ✅ No-code visual builders

## Dependencies

Key crates used:
- `tokio` - Async runtime
- `serde` / `serde_json` - Serialization
- `sha2` / `hex` - Cryptography
- `thiserror` - Error handling
- `chrono` - Time handling
- `uuid` - Unique identifiers
- `log` / `env_logger` - Logging

## License

MIT License

## Version

0.1.0 - Initial Release
