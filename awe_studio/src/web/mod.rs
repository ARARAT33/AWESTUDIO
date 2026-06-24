//! Web platform build tools (Web Apps & WordPress)

use crate::core::*;
use std::sync::Arc;
use tokio::sync::RwLock;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WebToolError {
    #[error("WASM compilation failed: {0}")]
    WasmCompilationFailed(String),
    #[error("Invalid HTML/JS: {0}")]
    InvalidWebSource(String),
    #[error("WordPress block error: {0}")]
    WordPressBlockError(String),
}

// ============================================================================
// Tool A: AweWebWasmPacker - Code-Based WASM Transpiler
// ============================================================================

/// AweWebWasmPacker - Transpiles front-end code to WebAssembly and HTML5 modules
pub struct AweWebWasmPacker {
    name: &'static str,
    optimization_level: Arc<RwLock<WasmOptLevel>>,
}

#[derive(Debug, Clone, Copy)]
pub enum WasmOptLevel {
    None,       // No optimization
    Speed,      // Optimize for speed
    Size,       // Optimize for size
    Aggressive, // Maximum optimization
}

impl AweWebWasmPacker {
    pub fn new() -> Self {
        Self {
            name: "AweWebWasmPacker",
            optimization_level: Arc::new(RwLock::new(WasmOptLevel::Speed)),
        }
    }
    
    /// Set optimization level
    pub async fn set_optimization(&self, level: WasmOptLevel) {
        *self.optimization_level.write().await = level;
    }
    
    /// Analyze web source code
    pub async fn analyze_web_source(&self, source: &str) -> WebSourceAnalysis {
        let mut analysis = WebSourceAnalysis {
            has_js: false,
            has_ts: false,
            has_css: false,
            has_html: false,
            module_count: 0,
            function_count: 0,
        };
        
        if source.contains("function") || source.contains("=>") || source.contains("export") {
            analysis.has_js = true;
            analysis.function_count = source.matches("function").count();
        }
        if source.contains(": ") && source.contains("interface") || source.contains("type ") {
            analysis.has_ts = true;
        }
        if source.contains("{") && (source.contains("color:") || source.contains("margin") || source.contains("padding")) {
            analysis.has_css = true;
        }
        if source.contains("<html") || source.contains("<div") || source.contains("<body") {
            analysis.has_html = true;
        }
        analysis.module_count = source.matches("import ").count();
        
        analysis
    }
    
    /// Generate mock WASM binary
    async fn generate_wasm_mock(&self, source: &str, _opt_level: WasmOptLevel) -> Result<Vec<u8>, WebToolError> {
        let mut wasm_mock = Vec::new();
        
        // WASM Magic number
        wasm_mock.extend_from_slice(&[0x00, b'a', b's', b'm']);
        // Version 1
        wasm_mock.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]);
        
        // Type section (section id = 1)
        wasm_mock.push(0x01);
        // Section size (mock)
        wasm_mock.extend_from_slice(&[0x04, 0x00, 0x00, 0x00]);
        // One function type
        wasm_mock.extend_from_slice(&[0x60, 0x00, 0x00]); // (func) -> ()
        
        // Function section (section id = 3)
        wasm_mock.push(0x03);
        wasm_mock.extend_from_slice(&[0x02, 0x01, 0x00]); // One function of type 0
        
        // Export section (section id = 7)
        wasm_mock.push(0x07);
        wasm_mock.extend_from_slice(&[0x09, 0x01, 0x04, 0x6d, 0x61, 0x69, 0x6e, 0x00, 0x00, 0x00]); // Export "main"
        
        // Code section (section id = 10)
        wasm_mock.push(0x0a);
        wasm_mock.extend_from_slice(&[0x04, 0x01, 0x02, 0x00, 0x0b]); // Empty function body
        
        // Add source hash as custom section
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(source.as_bytes());
        let hash = hasher.finalize();
        
        // Custom section
        wasm_mock.push(0x00); // Custom section id
        wasm_mock.extend_from_slice(&(hash.len() + 4) as u32).to_le_bytes()[..4].iter().copied());
        wasm_mock.extend_from_slice(b"awe_src");
        wasm_mock.extend_from_slice(&hash);
        
        Ok(wasm_mock)
    }
    
    /// Generate HTML5 wrapper
    async fn generate_html_wrapper(&self, wasm_name: &str) -> String {
        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>AWE Web App</title>
    <style>
        body {{ font-family: system-ui; margin: 0; padding: 20px; }}
        #app {{ max-width: 1200px; margin: 0 auto; }}
    </style>
</head>
<body>
    <div id="app"></div>
    <script>
        // Load WASM module
        async function loadWasm() {{
            const response = fetch('{wasm_name}.wasm');
            const {{ instance }} = await WebAssembly.instantiateStreaming(response);
            instance.exports.main();
        }}
        loadWasm();
    </script>
</body>
</html>"#,
            wasm_name = wasm_name
        )
    }
}

impl Default for AweWebWasmPacker {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl BuildTool for AweWebWasmPacker {
    fn name(&self) -> &'static str {
        self.name
    }
    
    fn platform(&self) -> TargetPlatform {
        TargetPlatform::Web
    }
    
    fn mode(&self) -> BuildMode {
        BuildMode::CodeBased
    }
    
    async fn compile(&self, input: &BuildInput) -> Result<BuildOutput, CoreError> {
        log::info!("AweWebWasmPacker: Compiling to WASM...");
        
        let analysis = self.analyze_web_source(&input.source).await;
        
        if !analysis.has_js && !analysis.has_ts {
            return Err(CoreError::InternalError("No JavaScript/TypeScript code found".to_string()));
        }
        
        let opt_level = *self.optimization_level.read().await;
        let wasm_binary = self.generate_wasm_mock(&input.source, opt_level).await
            .map_err(|e| CoreError::InternalError(e.to_string()))?;
        
        // Create package with WASM + HTML
        let mut package = Vec::new();
        package.extend_from_slice(&wasm_binary);
        package.extend_from_slice(b"\n---HTML_WRAPPER---\n");
        let html = self.generate_html_wrapper("app").await;
        package.extend_from_slice(html.as_bytes());
        
        let mut output = BuildOutput::new(TargetPlatform::Web, package, self.name);
        output.size = output.binary.len();
        output.metadata.warnings = vec![
            format!("Functions: {}, Modules: {}", analysis.function_count, analysis.module_count)
        ];
        
        log::info!("AweWebWasmPacker: Generated {} byte WASM package", output.size);
        Ok(output)
    }
}

// ============================================================================
// Tool B: AweWordPressVisualBlock - No-Code WordPress Visual Editor
// ============================================================================

/// WordPress block types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum WpBlockType {
    Paragraph,
    Heading,
    Image,
    Gallery,
    Quote,
    List,
    Button,
    Columns,
    MediaText,
    Cover,
    Group,
    Spacer,
    Separator,
    Html,
    Shortcode,
}

/// WordPress Block definition
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WordPressBlock {
    pub block_type: WpBlockType,
    pub id: String,
    pub attributes: serde_json::Value,
    pub inner_blocks: Vec<WordPressBlock>,
    pub inner_html: Option<String>,
}

/// AweWordPressVisualBlock - Visual editor for WordPress template system
pub struct AweWordPressVisualBlock {
    name: &'static str,
    theme_support: Arc<RwLock<Vec<String>>>,
}

impl AweWordPressVisualBlock {
    pub fn new() -> Self {
        Self {
            name: "AweWordPressVisualBlock",
            theme_support: Arc::new(RwLock::new(vec!["align-wide".to_string(), "editor-styles".to_string()])),
        }
    }
    
    /// Register theme support
    pub async fn add_theme_support(&self, feature: &str) {
        self.theme_support.write().await.push(feature.to_string());
    }
    
    /// Parse visual block configuration
    pub async fn parse_block_config(&self, config: &str) -> Result<WordPressBlock, WebToolError> {
        serde_json::from_str(config)
            .map_err(|e| WebToolError::WordPressBlockError(e.to_string()))
    }
    
    /// Generate Gutenberg block JSON
    async fn generate_block_json(&self, block: &WordPressBlock) -> Result<serde_json::Value, WebToolError> {
        let mut block_json = serde_json::json!({
            "blockName": match block.block_type {
                WpBlockType::Paragraph => "core/paragraph",
                WpBlockType::Heading => "core/heading",
                WpBlockType::Image => "core/image",
                WpBlockType::Gallery => "core/gallery",
                WpBlockType::Quote => "core/quote",
                WpBlockType::List => "core/list",
                WpBlockType::Button => "core/button",
                WpBlockType::Columns => "core/columns",
                WpBlockType::MediaText => "core/media-text",
                WpBlockType::Cover => "core/cover",
                WpBlockType::Group => "core/group",
                WpBlockType::Spacer => "core/spacer",
                WpBlockType::Separator => "core/separator",
                WpBlockType::Html => "core/html",
                WpBlockType::Shortcode => "core/shortcode",
            },
            "attrs": block.attributes,
            "innerBlocks": serde_json::json!([]),
            "innerHTML": block.inner_html.clone().unwrap_or_default(),
        });
        
        // Process inner blocks recursively
        let mut inner_blocks = Vec::new();
        for inner in &block.inner_blocks {
            let inner_json = self.generate_block_json(inner).await?;
            inner_blocks.push(inner_json);
        }
        block_json["innerBlocks"] = serde_json::json!(inner_blocks);
        
        Ok(block_json)
    }
    
    /// Generate PHP render callback
    async fn generate_php_callback(&self, block: &WordPressBlock) -> String {
        let block_name = match block.block_type {
            WpBlockType::Paragraph => "wp_block_paragraph",
            WpBlockType::Heading => "wp_block_heading",
            WpBlockType::Image => "wp_block_image",
            _ => "wp_block_generic",
        };
        
        format!(
            r#"
/**
 * Render callback for {block_type:?} block
 */
function {block_name}_render($attributes, $content) {{
    // Auto-generated by AweWordPressVisualBlock
    $output = '<div class="wp-block-{block_slug}">';
    $output .= $content;
    $output .= '</div>';
    return $output;
}}

register_block_type('{block_name}', array(
    'render_callback' => '{block_name}_render',
));
"#,
            block_type = block.block_type,
            block_slug = format!("{:?}", block.block_type).to_lowercase(),
        )
    }
    
    /// Build WordPress block package
    pub async fn build_wp_block(&self, config: &str) -> Result<Vec<u8>, WebToolError> {
        let block = self.parse_block_config(config).await?;
        let block_json = self.generate_block_json(&block).await?;
        let php_callback = self.generate_php_callback(&block).await;
        
        // Create package structure
        let mut package = Vec::new();
        
        // block.json
        package.extend_from_slice(b"=== block.json ===\n");
        let json_str = serde_json::to_string_pretty(&block_json).unwrap();
        package.extend_from_slice(json_str.as_bytes());
        
        // render.php
        package.extend_from_slice(b"\n\n=== render.php ===\n");
        package.extend_from_slice(php_callback.as_bytes());
        
        // index.js (block registration)
        package.extend_from_slice(b"\n\n=== index.js ===\n");
        package.extend_from_slice(b"import { registerBlockType } from '@wordpress/blocks';\n");
        package.extend_from_slice(b"import Edit from './edit';\n");
        package.extend_from_slice(b"import save from './save';\n");
        package.extend_from_slice(format!(
            "\nregisterBlockType('{}/{}', {{\n    edit: Edit,\n    save,\n}});\n",
            "awe-blocks", block.id
        ).as_bytes());
        
        Ok(package)
    }
}

impl Default for AweWordPressVisualBlock {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl BuildTool for AweWordPressVisualBlock {
    fn name(&self) -> &'static str {
        self.name
    }
    
    fn platform(&self) -> TargetPlatform {
        TargetPlatform::Web
    }
    
    fn mode(&self) -> BuildMode {
        BuildMode::NoCode
    }
    
    async fn compile(&self, input: &BuildInput) -> Result<BuildOutput, CoreError> {
        log::info!("AweWordPressVisualBlock: Building WordPress block...");
        
        let config = input.options.visual_layout
            .as_ref()
            .ok_or_else(|| CoreError::InternalError("No block config provided".to_string()))?;
        
        let binary = self.build_wp_block(config).await
            .map_err(|e| CoreError::InternalError(e.to_string()))?;
        
        let mut output = BuildOutput::new(TargetPlatform::Web, binary, self.name);
        output.size = output.binary.len();
        
        log::info!("AweWordPressVisualBlock: Generated {} byte WP block package", output.size);
        Ok(output)
    }
}

// Web source analysis structure
#[derive(Debug, Clone, Default)]
pub struct WebSourceAnalysis {
    pub has_js: bool,
    pub has_ts: bool,
    pub has_css: bool,
    pub has_html: bool,
    pub module_count: usize,
    pub function_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_wasm_packer_analysis() {
        let packer = AweWebWasmPacker::new();
        let source = r#"
function main() {
    console.log("Hello WASM");
}
export { main };
"#;
        
        let analysis = packer.analyze_web_source(source).await;
        assert!(analysis.has_js);
        assert_eq!(analysis.function_count, 1);
    }

    #[tokio::test]
    async fn test_wasm_packer_compile() {
        let packer = AweWebWasmPacker::new();
        let input = BuildInput {
            source: "function main() { return 42; }".to_string(),
            platform: TargetPlatform::Web,
            mode: BuildMode::CodeBased,
            options: BuildOptions::default(),
        };
        
        let output = packer.compile(&input).await.unwrap();
        assert_eq!(output.platform, TargetPlatform::Web);
        assert!(output.binary.starts_with(&[0x00, b'a', b's', b'm']));
    }

    #[tokio::test]
    async fn test_wp_visual_block() {
        let builder = AweWordPressVisualBlock::new();
        
        let config = r#"{
            "block_type": "Paragraph",
            "id": "intro-paragraph",
            "attributes": {"content": "Welcome to our site!", "dropCap": false},
            "inner_blocks": [],
            "inner_html": "<p>Welcome to our site!</p>"
        }"#;
        
        let input = BuildInput {
            source: String::new(),
            platform: TargetPlatform::Web,
            mode: BuildMode::NoCode,
            options: BuildOptions {
                visual_layout: Some(config.to_string()),
                ..Default::default()
            },
        };
        
        let output = builder.compile(&input).await.unwrap();
        assert_eq!(output.platform, TargetPlatform::Web);
        assert!(String::from_utf8_lossy(&output.binary).contains("block.json"));
    }
}
