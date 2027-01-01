//! AI Model abstraction layer.
//!
//! Trait-based interface supporting multiple AI providers (HuggingFace, Replicate, etc.)
//! with async job submission and progress tracking.

use crate::config::ProviderConfig;
use crate::job::{ImageJob, JobStatus, VideoJob};
use std::sync::Arc;
use thiserror::Error;

/// Error types for model operations
#[derive(Error, Debug)]
pub enum ModelError {
    #[error("Provider not enabled: {0}")]
    ProviderNotEnabled(String),
    #[error("API request failed: {0}")]
    RequestFailed(String),
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("Model not found: {0}")]
    ModelNotFound(String),
    #[error("Job failed: {0}")]
    JobFailed(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

/// The core model trait that all AI providers must implement.
/// This abstraction allows switching between providers without
/// changing the rest of the application code.
#[async_trait::async_trait]
pub trait Model: Send + Sync + 'static {
    /// Returns the human-readable name of this model
    fn name(&self) -> &str;

    /// Returns the provider kind (hf_api, replicate_api, etc.)
    fn provider_kind(&self) -> &str;

    /// Returns whether this model runs locally (no API key needed)
    fn is_local(&self) -> bool;

    /// Returns the context window size in tokens
    fn context_window(&self) -> usize;

    /// Returns input/output token prices (None = free)
    fn prices(&self) -> (Option<f64>, Option<f64>) {
        (None, None)
    }

    /// Submit an image generation job asynchronously.
    /// Returns a Job ID that can be polled for status/results.
    async fn generate_image(
        &self,
        config: &crate::models::ImageConfig,
    ) -> Result<ImageJob, ModelError>;

    /// Submit a video generation job asynchronously.
    async fn generate_video(
        &self,
        config: &crate::models::VideoConfig,
    ) -> Result<VideoJob, ModelError>;

    /// Poll a job for status update (override for custom polling logic)
    async fn poll_job(&self, _job: &crate::job::ImageJob) -> Result<JobStatus, ModelError> {
        // Default implementation - should be overridden per provider
        unimplemented!("Poll not implemented for {}", self.name())
    }
}

/// Image generation configuration
#[derive(Debug, Clone)]
pub struct ImageConfig {
    /// Positive prompt
    pub prompt: String,
    /// Negative prompt (what to avoid)
    pub negative_prompt: Option<String>,
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// Number of inference steps (higher = better, slower)
    pub steps: u32,
    /// Guidance scale for prompt adherence
    pub guidance_scale: f32,
    /// Random seed for reproducibility (None = random)
    pub seed: Option<u64>,
}

/// Video generation configuration
#[derive(Debug, Clone)]
pub struct VideoConfig {
    /// Prompt or description
    pub prompt: String,
    /// Duration in seconds
    pub duration: f32,
    /// Frame rate (fps)
    pub fps: f32,
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// Number of camera shots/scene cuts
    pub num_shots: u32,
    /// Guidance scale for prompt adherence
    pub guidance_scale: f32,
    /// Seed for reproducibility
    pub seed: Option<u64>,
}

/// HuggingFace API model implementation
#[derive(Clone)]
pub struct HfImageModel {
    /// Model endpoint ID (e.g., "stabilityai/stable-diffusion-xl-base-1.0")
    name: String,
    /// API key for authentication (set via environment)
    api_key: String,
    /// HF model endpoint
    endpoint: String,
}

impl HfImageModel {
    /// Create a new HuggingFace image model from a provider config
    pub fn new(config: &ProviderConfig) -> Result<Self, ModelError> {
        let enabled = config.enabled.unwrap_or(false);
        if !enabled {
            return Err(ModelError::ProviderNotEnabled(config.name.clone()));
        }

        let key = config
            .api_key
            .clone()
            .ok_or_else(|| ModelError::InvalidConfig("HF API key required".into()))?;

        Ok(Self {
            name: config.name.clone(),
            api_key: key,
            endpoint: config.endpoint.clone().unwrap_or_else(|| {
                "https://api-inference.huggingface.co/models/stabilityai/stable-diffusion-xl-base-1.0".into()
            }),
        })
    }

    /// Build the authorization header for HF API requests
    /// HuggingFace uses Bearer token authentication: Authorization: Bearer <token>
    fn auth_header(&self) -> (&'static str, String) {
        ("Authorization", format!("Bearer {}", self.api_key))
    }
}

#[async_trait::async_trait]
impl Model for HfImageModel {
    fn name(&self) -> &str {
        &self.name
    }

    fn provider_kind(&self) -> &str {
        "hf_api"
    }

    fn is_local(&self) -> bool {
        false
    }

    fn context_window(&self) -> usize {
        // HF Inference API has effective limits per request
        512
    }

    fn prices(&self) -> (Option<f64>, Option<f64>) {
        // HuggingFace Inference API is free for non-commercial use
        (Some(0.0), Some(0.0))
    }

    async fn generate_image(
        &self,
        config: &crate::models::ImageConfig,
    ) -> Result<ImageJob, ModelError> {
        // Input validation
        if config.prompt.trim().is_empty() {
            return Err(ModelError::InvalidConfig("Prompt cannot be empty".into()));
        }
        if config.width == 0 || config.height == 0 {
            return Err(ModelError::InvalidConfig(
                "Dimensions must be positive".into(),
            ));
        }
        if config.steps < 1 || config.steps > 150 {
            return Err(ModelError::InvalidConfig(
                "Steps must be between 1 and 150".into(),
            ));
        }
        if config.guidance_scale < 1.0 || config.guidance_scale > 20.0 {
            return Err(ModelError::InvalidConfig(
                "Guidance scale must be between 1.0 and 20.0".into(),
            ));
        }

        // Create the job
        let job = ImageJob::new(self.name.clone(), config.clone());

        // Submit to HF API asynchronously
        let job_clone = job.clone();
        // Submit to HF API asynchronously; status is tracked via job polling
        let _handle = tokio::spawn(async move {
            let _ = Self::submit_to_hf_api(&self, &config, &job).await;
        });

        Ok(job)
    }

    async fn generate_video(
        &self,
        _config: &crate::models::VideoConfig,
    ) -> Result<VideoJob, ModelError> {
        Err(ModelError::RequestFailed(
            "Video generation not yet available on this model".into(),
        ))
    }

    async fn poll_job(&self, job: &crate::job::ImageJob) -> Result<JobStatus, ModelError> {
        // Poll the HF Inference API /poll endpoint
        let client = reqwest::Client::new();
        let url = format!("{}/poll", self.endpoint);

        let resp = client
            .post(&url)
            .json(&serde_json::json!({
                "id": job.id,
            }))
            .header("Authorization", format!("Bearer {}", &self.api_key))
            .send()
            .await
            .map_err(|e| ModelError::RequestFailed(format!("HTTP request failed: {e}")))?;

        let status = resp.status().as_u16().unwrap_or(0);

        let body = resp.text().await.unwrap_or_default();

        if status == 200 {
            // Check if completed
            // HF returns status "succeeded", "processing", "failed"
            if body.contains("\"status\":\"succeeded\"")
                || body.contains("\"status\":\"completed\"")
            {
                Ok(JobStatus::Completed)
            } else if body.contains("\"status\":\"processing\"") {
                Ok(JobStatus::Processing)
            } else {
                Ok(JobStatus::Failed)
            }
        } else {
            Err(ModelError::RequestFailed(format!(
                "HF API returned status {status}"
            )))
        }
    }
}

impl HfImageModel {
    /// Submit generation request to HuggingFace Inference API
    async fn submit_to_hf_api(
        model: &Self,
        config: &crate::models::ImageConfig,
        job: &crate::job::ImageJob,
    ) -> Result<(), ModelError> {
        let client = reqwest::Client::new();

        let payload = serde_json::json!({
            "prompt": config.prompt,
            "negative_prompt": config.negative_prompt,
            "width": config.width,
            "height": config.height,
            "steps": config.steps,
            "guidance_scale": config.guidance_scale,
            "seed": config.seed,
        });

        let resp = client
            .post(&model.endpoint)
            .json(&payload)
            .header("Authorization", format!("Bearer {}", &model.api_key))
            .send()
            .await
            .map_err(|e| ModelError::RequestFailed(format!("HTTP request failed: {e}")))?;

        let status = resp.status();

        if !status.is_client_error() && !status.is_server_error() {
            // Accept 2xx and some 4xx/5xx that may still have a job ID
            let text = resp.text().await.unwrap_or_default();
            // HF Inference API can return immediately with a job ID or the result
            // For now, assume the call succeeded if we get a non-error response
            Ok(())
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(ModelError::RequestFailed(format!(
                "HF API error {status}: {text}"
            )))
        }
    }
}

/// Replicate API model implementation (skeleton - provider integration pending)
#[derive(Clone)]
pub struct ReplicateModel {
    name: String,
    api_key: String,
}

#[async_trait::async_trait]
impl Model for ReplicateModel {
    fn name(&self) -> &str {
        &self.name
    }

    fn provider_kind(&self) -> &str {
        "replicate_api"
    }

    fn is_local(&self) -> bool {
        false
    }

    fn context_window(&self) -> usize {
        4096
    }

    fn prices(&self) -> (Option<f64>, Option<f64>) {
        // Replicate pricing varies by model
        (Some(0.01), Some(0.02)) // example: $0.01 input, $0.02 output per million tokens
    }

    async fn generate_image(
        &self,
        _config: &crate::models::ImageConfig,
    ) -> Result<ImageJob, ModelError> {
        Err(ModelError::RequestFailed(
            "Replicate image generation not yet implemented".into(),
        ))
    }

    async fn generate_video(
        &self,
        _config: &crate::models::VideoConfig,
    ) -> Result<VideoJob, ModelError> {
        // TODO: Implement Replicate video generation
        // For now, return a queued job that can be polled
        let job = VideoJob::new("replicate".into(), _config.clone().into());
        // Spawn async polling task here in future implementation
        Err(ModelError::RequestFailed(
            "Replicate video generation not yet implemented - use HuggingFace for now".into(),
        ))
    }
}

/// Local Stable Diffusion WebUI client
#[derive(Clone)]
pub struct LocalSdxxModel {
    name: String,
    base_url: String,
    api_key: String, // Optional for local setups
}

#[async_trait::async_trait]
impl Model for LocalSdxxModel {
    fn name(&self) -> &str {
        &self.name
    }

    fn provider_kind(&self) -> &str {
        "sdxl_local"
    }

    fn is_local(&self) -> bool {
        true
    }

    fn context_window(&self) -> usize {
        768 // SD WebUI default
    }

    fn prices(&self) -> (Option<f64>, Option<f64>) {
        (None, None) // Free when self-hosted
    }

    async fn generate_image(
        &self,
        config: &crate::models::ImageConfig,
    ) -> Result<ImageJob, ModelError> {
        // Submit to local SD WebUI txt2img API
        let job = ImageJob::new(self.name.clone(), config.clone());

        let client = reqwest::Client::new();
        let payload = serde_json::json!({
            "prompt": config.prompt,
            "negative_prompt": config.negative_prompt,
            "width": config.width,
            "height": config.height,
            "steps": config.steps,
            "guidance_scale": config.guidance_scale,
            "seed": config.seed,
        });

        let url = format!("{}/sdapi/v1/txt2img", self.base_url);

        let resp = client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| ModelError::RequestFailed(format!("HTTP request failed: {e}")))?;

        if resp.status().is_success() {
            let body = resp.json::<serde_json::Value>().await.unwrap_or_default();
            // Extract video/job ID from response
            if let Some(id) = body
                .get("images")
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.first())
                .and_then(|obj| obj.get("name"))
                .and_then(|n| n.as_str())
            {
                job.id = id.to_string();
            }
            job.status = JobStatus::Processing;
            Ok(job)
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(ModelError::RequestFailed(format!("SD WebUI error: {text}")))
        }
    }

    async fn generate_video(
        &self,
        _config: &crate::models::VideoConfig,
    ) -> Result<VideoJob, ModelError> {
        Err(ModelError::RequestFailed(
            "Local video generation not yet implemented".into(),
        ))
    }
}
