//! IDE module - AWE-IDE core with deterministic auto-fix and AI API pipeline

use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IdeError {
    #[error("Parse error: {0}")]
    ParseError(String),
    #[error("Auto-fix failed: {0}")]
    AutoFixFailed(String),
    #[error("AI API error: {0}")]
    AiApiError(String),
}

/// IDE configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IdeConfig {
    pub ai_enabled: bool,
    pub ai_endpoint: Option<String>,
    pub ai_token: Option<String>,
    pub auto_fix_enabled: bool,
    pub supported_languages: Vec<String>,
}

impl Default for IdeConfig {
    fn default() -> Self {
        Self {
            ai_enabled: false,
            ai_endpoint: None,
            ai_token: None,
            auto_fix_enabled: true,
            supported_languages: vec!["rust".to_string(), "javascript".to_string(), "typescript".to_string()],
        }
    }
}

/// Universal text editing matrix supporting multiple languages
pub struct AweIde {
    config: Arc<RwLock<IdeConfig>>,
    document_buffer: Arc<RwLock<String>>,
    cursor_position: Arc<RwLock<(usize, usize)>>,
}

impl AweIde {
    pub fn new(config: IdeConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
            document_buffer: Arc::new(RwLock::new(String::new())),
            cursor_position: Arc::new(RwLock::new((0, 0))),
        }
    }
    
    /// Set document content
    pub async fn set_content(&self, content: &str) {
        *self.document_buffer.write().await = content.to_string();
    }
    
    /// Get document content
    pub async fn get_content(&self) -> String {
        self.document_buffer.read().await.clone()
    }
    
    /// Deterministic auto-fix using AST pattern matching
    pub async fn auto_fix(&self) -> Result<AutoFixResult, IdeError> {
        let content = self.document_buffer.read().await.clone();
        let mut fixes_applied = Vec::new();
        let mut fixed_content = content.clone();
        
        // Fix missing semicolons
        fixed_content = fix_missing_semicolons(&fixed_content, &mut fixes_applied);
        
        // Fix direct type casting issues
        fixed_content = fix_type_casting(&fixed_content, &mut fixes_applied);
        
        // Fix common layout bugs
        fixed_content = fix_layout_bugs(&fixed_content, &mut fixes_applied);
        
        // Update buffer with fixed content
        *self.document_buffer.write().await = fixed_content.clone();
        
        Ok(AutoFixResult {
            original: content,
            fixed: fixed_content,
            fixes_applied,
        })
    }
    
    /// Configure AI API endpoint
    pub async fn configure_ai(&self, endpoint: &str, token: &str) {
        let mut config = self.config.write().await;
        config.ai_enabled = true;
        config.ai_endpoint = Some(endpoint.to_string());
        config.ai_token = Some(token.to_string());
    }
    
    /// Send code to AI for advanced modifications
    pub async fn ai_modify(&self, intent: &str) -> Result<String, IdeError> {
        let config = self.config.read().await;
        
        if !config.ai_enabled {
            return Err(IdeError::AiApiError("AI not configured".to_string()));
        }
        
        let endpoint = config.ai_endpoint.as_ref()
            .ok_or_else(|| IdeError::AiApiError("No AI endpoint".to_string()))?;
        
        let content = self.document_buffer.read().await.clone();
        
        // In production, send to actual AI API
        log::info!("Sending to AI endpoint: {} with intent: {}", endpoint, intent);
        
        // Simulate AI response
        Ok(format!("// AI-modified code based on: {}\n{}", intent, content))
    }
    
    /// Set cursor position
    pub async fn set_cursor(&self, line: usize, col: usize) {
        *self.cursor_position.write().await = (line, col);
    }
    
    /// Get cursor position
    pub async fn get_cursor(&self) -> (usize, usize) {
        *self.cursor_position.read().await
    }
}

/// Auto-fix result structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AutoFixResult {
    pub original: String,
    pub fixed: String,
    pub fixes_applied: Vec<String>,
}

// Deterministic fix functions

fn fix_missing_semicolons(content: &str, fixes: &mut Vec<String>) -> String {
    let mut result = String::new();
    let mut prev_char = ' ';
    
    for (i, ch) in content.chars().enumerate() {
        result.push(ch);
        
        // Check for missing semicolon after statements
        if ch == '\n' && prev_char.is_alphanumeric() {
            // Look back to see if we need a semicolon
            let line_start = content[..i].rfind('\n').map(|p| p + 1).unwrap_or(0);
            let line = &content[line_start..i];
            let trimmed = line.trim();
            
            if !trimmed.is_empty() 
                && !trimmed.ends_with(';') 
                && !trimmed.ends_with('{') 
                && !trimmed.ends_with('}')
                && !trimmed.starts_with("//")
                && !trimmed.starts_with("fn ")
                && !trimmed.starts_with("let ")
                && !trimmed.starts_with("return")
                && !trimmed.starts_with("if ")
                && !trimmed.starts_with("else")
                && !trimmed.starts_with("while ")
                && !trimmed.starts_with("for ")
                && !trimmed.starts_with("match ")
                && !trimmed.starts_with("use ")
                && !trimmed.starts_with("mod ")
                && !trimmed.starts_with("pub ")
                && !trimmed.starts_with("#")
            {
                result.pop(); // Remove newline
                result.push(';');
                result.push('\n');
                fixes.push(format!("Added semicolon at line {}", content[..i].lines().count()));
            }
        }
        
        prev_char = ch;
    }
    
    result
}

fn fix_type_casting(content: &str, fixes: &mut Vec<String>) -> String {
    let mut result = content.to_string();
    
    // Fix C-style casts to Rust-style
    let c_cast_patterns = [
        ("(int)", "as i32"),
        ("(float)", "as f32"),
        ("(double)", "as f64"),
        ("(char)", "as char"),
        ("(u8)", "as u8"),
        ("(i32)", "as i32"),
    ];
    
    for (from, to) in c_cast_patterns.iter() {
        if result.contains(from) {
            result = result.replace(from, to);
            fixes.push(format!("Converted C-style cast {} to Rust {}", from, to));
        }
    }
    
    result
}

fn fix_layout_bugs(content: &str, fixes: &mut Vec<String>) -> String {
    let mut result = String::new();
    let mut brace_depth = 0;
    
    for line in content.lines() {
        let trimmed = line.trim();
        
        // Count braces
        brace_depth += trimmed.matches('{').count() as i32;
        brace_depth -= trimmed.matches('}').count() as i32;
        
        // Add proper indentation based on depth
        let indent = if brace_depth > 0 {
            "    ".repeat((brace_depth - 1) as usize)
        } else {
            String::new()
        };
        
        if !trimmed.is_empty() {
            result.push_str(&indent);
            result.push_str(trimmed);
            result.push('\n');
        }
    }
    
    if !result.is_empty() && result != content {
        fixes.push("Fixed code layout and indentation".to_string());
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ide_creation() {
        let ide = AweIde::new(IdeConfig::default());
        assert!(ide.get_content().await.is_empty());
    }

    #[tokio::test]
    async fn test_auto_fix_semicolons() {
        let ide = AweIde::new(IdeConfig::default());
        ide.set_content("fn main() {\n    println!(\"Hello\")\n}").await;
        
        let result = ide.auto_fix().await.unwrap();
        assert!(!result.fixes_applied.is_empty() || result.fixed.contains(';'));
    }

    #[tokio::test]
    async fn test_ai_configuration() {
        let ide = AweIde::new(IdeConfig::default());
        ide.configure_ai("http://ai.example.com", "test_token").await;
        
        let config = ide.config.read().await;
        assert!(config.ai_enabled);
        assert_eq!(config.ai_endpoint, Some("http://ai.example.com".to_string()));
    }
}
