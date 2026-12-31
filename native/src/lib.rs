//! Kivixa Native Rust Library
//!
//! This library provides the native Rust backend for Kivixa's AI features:
//! - Multi-model inference engine with llama.cpp (Phi-4, Qwen, Functionary)
//! - Model Context Protocol (MCP) for AI-powered tool execution
//! - Vector embeddings for semantic search

mod frb_generated;

pub mod api;
pub mod embeddings;
pub mod inference;
pub mod mcp;

pub use api::*;
