//! Application configuration and API key management.
//!
//! Handles provider configuration, API key storage, and secure defaults.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Provider configuration for an AI service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Human-readable provider name
    pub name: String,
    /// Provider kind: "hf_api", "replicate_api", "sdxl_local", etc.
    pub kind: String,
    /// Whether this provider is enabled
    pub enabled: Option<bool>,
    /// API key (read from environment variable in production)
    #[serde(skip)]
    pub api_key: Option<String>,
    /// Custom endpoint URL (optional, uses provider default if omitted)
    pub endpoint: Option<String>,
    /// Pricing: input tokens per million
    #[serde(default)]
    pub price_input_per_mtok: f64,
    /// Pricing: output tokens per million
    #[serde(default)]
    pub price_output_per_mtok: f64,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            kind: String::new(),
            enabled: Some(true),
            api_key: None,
            endpoint: None,
            price_input_per_mtok: 0.0,
            price_output_per_mtok: 0.0,
        }
    }
}

/// Full application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Available AI providers
    #[serde(default)]
    pub providers: BTreeMap<String, ProviderConfig>,
    /// Default provider for generation
    #[serde(default)]
    pub default_provider: String,
    /// Global default steps for image generation
    #[serde(default = "default_steps")]
    pub default_steps: u32,
    /// Global default guidance scale
    #[serde(default = "default_guidance")]
    pub default_guidance: f32,
    /// Global default max context tokens
    #[serde(default = "default_context_tokens")]
    pub context_tokens: usize,
}

fn default_steps() -> u32 {
    20
}

fn default_guidance() -> f32 {
    7.5
}

fn default_context_tokens() -> usize {
    512
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut providers = BTreeMap::new();

        // Add HuggingFace as default free provider
        providers.insert(
            "hf_api".to_string(),
            ProviderConfig {
                name: "HuggingFace Inference API".to_string(),
                kind: "hf_api".to_string(),
                enabled: Some(true),
                api_key: None, // Set via HF_API_KEY env var
                endpoint: Some("https://api-inference.huggingface.co/models".to_string()),
                price_input_per_mtok: 0.0,
                price_output_per_mtok: 0.0,
            },
        );

        Self {
            providers,
            default_provider: "hf_api".to_string(),
            default_steps: 20,
            default_guidance: 7.5,
            context_tokens: 512,
        }
    }
}

impl AppConfig {
    /// Get the default provider config, or None if not found
    pub fn get_default_provider(&self) -> Option<&ProviderConfig> {
        self.providers.get(&self.default_provider)
    }

    /// Get a specific provider config by name
    pub fn get_provider(&self, name: &str) -> Option<&ProviderConfig> {
        self.providers.get(name)
    }

    /// List all enabled providers
    pub fn enabled_providers(&self) -> Vec<&ProviderConfig> {
        self.providers
            .values()
            .filter(|p| p.enabled.unwrap_or(true))
            .collect()
    }

    /// Validate that the default provider has an API key
    pub fn validate_default_provider(&self) -> Result<(), config::Error> {
        let provider = self
            .get_default_provider()
            .ok_or_else(|| config::Error::NoDefaultProvider)?;

        if provider.enabled.unwrap_or(true)
            && provider
                .api_key
                .as_ref()
                .map(|k| k.is_empty())
                .unwrap_or(true)
        {
            return Err(config::Error::MissingApiKey(self.default_provider.clone()));
        }

        Ok(())
    }
}

/// Error types for configuration operations
#[derive(Error, Debug)]
pub enum Error {
    #[error("No default provider configured")]
    NoDefaultProvider,
    #[error("Missing API key for provider: {0}")]
    MissingApiKey(String),
    #[error("Provider not enabled: {0}")]
    ProviderNotEnabled(String),
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("API key exposure detected")]
    KeyExposure,
}

/// Load configuration from TOML string
pub fn from_toml_str(toml_str: &str) -> Result<AppConfig, toml::de::Error> {
    let config: AppConfig = toml::from_str(toml_str)?;
    config.validate_default_provider()?;
    Ok(config)
}

/// Load configuration from TOML file path
pub fn from_toml_file(
    path: &std::path::Path,
) -> Result<AppConfig, (toml::de::Error, std::io::Error)> {
    let content = std::fs::read_to_string(path).map_err(|e| (toml::de::Error::Io(e), e))?;
    from_toml_str(&content)
}

/// Save configuration to TOML file
pub fn to_toml_file(config: &AppConfig, path: &std::path::Path) -> Result<(), std::io::Error> {
    let toml_str = toml::to_string_pretty(config)?;
    std::fs::write(path, toml_str)?;
    Ok(())
}

/// Extract API key from environment variable for a given provider
pub fn env_api_key(provider_name: &str) -> Option<String> {
    // Try common env var patterns
    [
        format!("{}_API_KEY", provider_name.to_uppercase()),
        format!("{}_KEY", provider_name.to_uppercase()),
        format!("HF_API_KEY"),        // HuggingFace default
        format!("REPLICATE_API_KEY"), // Replicate default
    ]
    .iter()
    .filter_map(|var| std::env::var(var).ok())
    .next()
}
