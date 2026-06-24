//! AWE Studio v0.1 - Cross-platform Desktop Engine
//! 
//! A production-grade Rust engine for ultra-high performance development
//! targeting Windows, Linux, Android, and Web platforms.

pub mod core;
pub mod ide;
pub mod emulator;
pub mod network;
pub mod identity;
pub mod logging;
pub mod awes_plus;
pub mod awes_local;
pub mod admin;
pub mod forge;

// Platform-specific modules
pub mod windows;
pub mod linux;
pub mod android;
pub mod web;

// Utilities
pub mod utils;

#[cfg(test)]
mod tests;

pub use core::*;
pub use identity::IdentityManager;
pub use logging::CentralLogger;
pub use admin::AdminClient;
pub use forge::AweForge;
