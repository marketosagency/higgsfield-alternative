//! Higgsfield Alternative - AI Creative Production Platform
//!
//! A production-grade AI creative platform with image generation, video pipelines,
//! and creative tools. Rust backend with Next.js frontend integration.

pub mod config;
pub mod job;
pub mod models;
pub mod tools;

pub use config::{AppConfig, ProviderConfig};
pub use job::{ImageJob, JobQueue, JobStatus, VideoJob};
pub use models::{
    HfImageModel, ImageConfig, LocalSdxxModel, Model, ModelError, ReplicateModel, VideoConfig,
};
pub use tools::{background_removal, face_swap};

/// Platform version
pub const VERSION: &str = "0.2.0";

/// Initialize the platform with default configuration
pub fn init() -> Result<AppConfig, config::Error> {
    let mut config = AppConfig::default();

    // Load API keys from environment
    if let Some(key) = config::env_api_key("hf") {
        if let Some(p) = config.providers.get_mut("hf_api") {
            p.api_key = Some(key);
        }
    }

    Ok(config)
}

/// Get all enabled model instances
pub fn get_models(config: &AppConfig) -> Vec<Box<dyn Model>> {
    let mut instances: Vec<Box<dyn Model>> = Vec::new();

    for (_, provider) in &config.providers {
        if !provider.enabled.unwrap_or(true) {
            continue;
        }

        match provider.kind.as_str() {
            "hf_api" => {
                if let Ok(m) = HfImageModel::new(provider) {
                    instances.push(Box::new(m));
                }
            }
            "replicate_api" => {
                // Replicate model initialization logic
            }
            "sdxl_local" => {
                // Local SDXL initialization logic
            }
            _ => {}
        }
    }

    instances
}
