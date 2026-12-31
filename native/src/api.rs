//! Flutter Rust Bridge API
//!
//! This module exposes functions to Dart via flutter_rust_bridge.
//! These are the entry points called from Flutter.

use anyhow::Result;
use flutter_rust_bridge::frb;
use std::path::PathBuf;

use crate::embeddings::{self, EmbeddingEntry, SimilarityResult};
use crate::inference::{self, InferenceConfig, ModelType};
use crate::mcp;

// Initialization

/// Initialize an AI model from the given path (auto-detects model type)
#[frb(sync)]
pub fn init_model(model_path: String) -> Result<()> {
    inference::init_model(model_path, None)
}

/// Initialize the model with custom configuration
/// model_type: 0 = Phi4, 1 = Qwen, 2 = Functionary (auto-detected if not in range)
#[frb]
#[allow(clippy::too_many_arguments)]
pub fn init_model_with_config(
    model_path: String,
    n_gpu_layers: u32,
    n_ctx: u32,
    n_threads: i32,
    temperature: f32,
    top_p: f32,
    max_tokens: u32,
    model_type: Option<i32>,
) -> Result<()> {
    let detected_type = match model_type {
        Some(0) => ModelType::Phi4,
        Some(1) => ModelType::Qwen,
        Some(2) => ModelType::Functionary,
        _ => {
            // Auto-detect from path
            let lower = model_path.to_lowercase();
            if lower.contains("qwen")
                || lower.contains("qwopus")
                || lower.contains("deepseek-r1-distill-qwen")
                || lower.contains("smollm2")
                || lower.contains("smollm3")
                || lower.contains("smolvlm")
            {
                ModelType::Qwen
            } else if lower.contains("functionary") || lower.contains("function-gemma") {
                ModelType::Functionary
            } else {
                ModelType::Phi4
            }
        }
    };

    let config = InferenceConfig {
        n_gpu_layers,
        n_ctx,
        n_threads,
        temperature,
        top_p,
        max_tokens,
        model_type: detected_type,
    };
    inference::init_model(model_path, Some(config))
}

/// Get the loaded model type (0 = Phi4, 1 = Qwen, 2 = Functionary, -1 = not loaded)
#[frb(sync)]
pub fn get_model_type() -> i32 {
    match inference::get_model_type() {
        Some(ModelType::Phi4) => 0,
        Some(ModelType::Qwen) => 1,
        Some(ModelType::Functionary) => 2,
        None => -1,
    }
}

/// Check if the model is loaded
#[frb(sync)]
pub fn is_model_loaded() -> bool {
    inference::is_model_loaded()
}

/// Unload the model and free resources
#[frb(sync)]
pub fn unload_model() {
    inference::unload_model()
}

/// Get the embedding dimension of the loaded model
#[frb(sync)]
pub fn get_embedding_dimension() -> Result<usize> {
    inference::get_embedding_dimension()
}

// Text Generation

/// Generate text completion from a prompt
#[frb]
pub fn generate_text(prompt: String, max_tokens: Option<u32>) -> Result<String> {
    inference::generate_text(prompt, max_tokens)
}

/// Chat completion with conversation history
///
/// Messages should be a list of (role, content) tuples where role is
/// "system", "user", or "assistant"
#[frb]
pub fn chat_completion(messages: Vec<(String, String)>, max_tokens: Option<u32>) -> Result<String> {
    inference::chat_completion(messages, max_tokens)
}

/// Extract topics from note content
#[frb]
pub fn extract_topics(text: String, num_topics: Option<u32>) -> Result<Vec<String>> {
    inference::extract_topics(text, num_topics)
}

// Embeddings

/// Get embedding for text
#[frb]
pub fn get_embedding(text: String) -> Result<Vec<f32>> {
    inference::get_embedding(text)
}

/// Compute embeddings for multiple texts
#[frb]
pub fn batch_embed(texts: Vec<String>) -> Result<Vec<EmbeddingEntry>> {
    embeddings::batch_embed(texts)
}

/// Find similar entries to a query embedding
#[frb]
pub fn find_similar(
    query: Vec<f32>,
    entries: Vec<EmbeddingEntry>,
    top_k: usize,
    threshold: f32,
) -> Vec<SimilarityResult> {
    embeddings::find_similar(&query, &entries, top_k, threshold)
}

/// Semantic search: embed query and find similar entries
#[frb]
pub fn semantic_search(
    query_text: String,
    entries: Vec<EmbeddingEntry>,
    top_k: usize,
) -> Result<Vec<SimilarityResult>> {
    embeddings::semantic_search(query_text, &entries, top_k)
}

/// A cluster of embedding IDs
#[derive(Debug, Clone)]
#[frb]
pub struct EmbeddingCluster {
    /// IDs of embeddings in this cluster
    pub ids: Vec<String>,
}

/// Cluster embeddings by similarity
#[frb]
pub fn cluster_embeddings(entries: Vec<EmbeddingEntry>, threshold: f32) -> Vec<EmbeddingCluster> {
    embeddings::cluster_embeddings(&entries, threshold)
        .into_iter()
        .map(|ids| EmbeddingCluster { ids })
        .collect()
}

/// Compute cosine similarity between two vectors
#[frb(sync)]
pub fn cosine_similarity(a: Vec<f32>, b: Vec<f32>) -> f32 {
    embeddings::cosine_similarity(&a, &b)
}

// Utility

/// Simple health check
#[frb(sync)]
pub fn health_check() -> String {
    "Kivixa Native OK".to_string()
}

/// Get version info
#[frb(sync)]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

// MCP (Model Context Protocol) - AI Tool Execution

pub use crate::mcp::{
    MCPConfig, MCPParamType, MCPParameter, MCPTool, MCPToolCall, MCPToolResult, TaskCategory,
};

/// Initialize the MCP system with configuration
///
/// # Arguments
/// * `base_path` - Base path for file operations (browse/ directory)
/// * `max_file_size` - Maximum file size in bytes (default: 10MB)
/// * `allowed_extensions` - Optional list of allowed file extensions
#[frb]
pub fn init_mcp(
    base_path: String,
    max_file_size: Option<usize>,
    allowed_extensions: Option<Vec<String>>,
) -> Result<()> {
    mcp::init_mcp(PathBuf::from(base_path), max_file_size, allowed_extensions)
}

/// Check if MCP is initialized
#[frb(sync)]
pub fn is_mcp_initialized() -> bool {
    mcp::is_mcp_initialized()
}

/// Validate a file path for MCP operations
///
/// # Arguments
/// * `path` - Relative path to validate
///
/// # Returns
/// * `true` if path is valid and within sandbox
#[frb(sync)]
pub fn mcp_validate_path(path: String) -> bool {
    mcp::validate_path(&path).is_ok()
}

/// Read a file via MCP
///
/// # Arguments
/// * `path` - Relative path within browse/ folder
///
/// # Returns
/// * File contents as string
#[frb]
pub fn mcp_read_file(path: String) -> Result<String> {
    mcp::read_file(&path)
}

/// Write a file via MCP
///
/// # Arguments
/// * `path` - Relative path within browse/ folder
/// * `content` - Content to write
#[frb]
pub fn mcp_write_file(path: String, content: String) -> Result<()> {
    mcp::write_file(&path, &content)
}

/// Delete a file via MCP
///
/// # Arguments
/// * `path` - Relative path within browse/ folder
#[frb]
pub fn mcp_delete_file(path: String) -> Result<()> {
    mcp::delete_file(&path)
}

/// Create a folder via MCP
///
/// # Arguments
/// * `path` - Relative path within browse/ folder
#[frb]
pub fn mcp_create_folder(path: String) -> Result<()> {
    mcp::create_folder(&path)
}

/// List files in a directory via MCP
///
/// # Arguments
/// * `path` - Relative path within browse/ folder (empty for root)
///
/// # Returns
/// * List of file/folder names
#[frb]
pub fn mcp_list_files(path: String) -> Result<Vec<String>> {
    mcp::list_files(&path)
}

/// Get tool schemas for AI prompt construction
///
/// # Returns
/// * JSON string containing tool schemas
#[frb(sync)]
pub fn mcp_get_tool_schemas() -> String {
    mcp::get_tool_schemas()
}

/// Parse a tool call from AI response
///
/// # Arguments
/// * `json` - JSON string representing the tool call
///
/// # Returns
/// * Parsed tool call structure
#[frb]
pub fn mcp_parse_tool_call(json: String) -> Result<MCPToolCall> {
    mcp::parse_tool_call(&json)
}

/// Execute a tool call
///
/// # Arguments
/// * `tool_call` - The tool call to execute
///
/// # Returns
/// * Result of the tool execution
#[frb]
pub fn mcp_execute_tool_call(tool_call: MCPToolCall) -> MCPToolResult {
    mcp::execute_tool_call(&tool_call)
}

/// Classify a task based on user message
///
/// # Arguments
/// * `message` - User message to classify
///
/// # Returns
/// * Task category (Conversation, ToolUse, CodeGeneration)
#[frb(sync)]
pub fn mcp_classify_task(message: String) -> TaskCategory {
    mcp::classify_task(&message)
}

/// Get the recommended model for a task category
///
/// # Arguments
/// * `category` - Task category
///
/// # Returns
/// * Model name string
#[frb(sync)]
pub fn mcp_get_model_for_task(category: TaskCategory) -> String {
    mcp::get_model_name_for_task(category).to_string()
}

/// Get all available MCP tools
#[frb(sync)]
pub fn mcp_get_all_tools() -> Vec<MCPTool> {
    MCPTool::all()
}

/// Get tool name
#[frb(sync)]
pub fn mcp_get_tool_name(tool: MCPTool) -> String {
    tool.name().to_string()
}

/// Get tool description
#[frb(sync)]
pub fn mcp_get_tool_description(tool: MCPTool) -> String {
    tool.description().to_string()
}

/// Get tool parameters
#[frb(sync)]
pub fn mcp_get_tool_parameters(tool: MCPTool) -> Vec<MCPParameter> {
    tool.parameters()
}
