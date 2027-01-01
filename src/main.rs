//! Higgsfield Alternative - Axum HTTP Server
//!
//! Main entry point for the Axum HTTP server that provides API endpoints
//! for image generation, model listing, and job status tracking.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use tower_http::cors::{Any, CorsLayer};

use higgsfield_alternative::{AppConfig, HfImageModel, ImageConfig, ImageJob, JobQueue};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub queue: Arc<JobQueue>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = higgsfield_alternative::init().unwrap_or_default();
    let app_state = AppState {
        config: Arc::new(config),
        queue: Arc::new(JobQueue::default()),
    };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/models", get(list_models))
        .route("/api/generate", post(generate_image))
        .route("/api/jobs/:id", get(get_job))
        .route("/api/jobs", get(list_jobs))
        .layer(cors)
        .with_state(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    tracing::info!("Higgsfield Alternative backend starting on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> impl axum::response::IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "version": higgsfield_alternative::VERSION
    }))
}

async fn list_models(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let mut models_list = Vec::new();

    for (key, provider) in &state.config.providers {
        models_list.push(serde_json::json!({
            "id": key,
            "name": provider.name,
            "kind": provider.kind,
            "local": provider.kind == "sdxl_local",
            "price_input_per_mtok": provider.price_input_per_mtok,
            "price_output_per_mtok": provider.price_output_per_mtok,
        }));
    }

    Json(serde_json::json!({
        "models": models_list
    }))
}

#[derive(serde::Deserialize)]
struct GenerateRequest {
    prompt: String,
    negative_prompt: Option<String>,
    #[serde(default = "default_width")]
    width: u32,
    #[serde(default = "default_height")]
    height: u32,
    #[serde(default = "default_steps")]
    steps: u32,
    #[serde(default = "default_guidance")]
    guidance_scale: f32,
    seed: Option<u64>,
    model: Option<String>,
}

fn default_width() -> u32 {
    1024
}
fn default_height() -> u32 {
    1024
}
fn default_steps() -> u32 {
    20
}
fn default_guidance() -> f32 {
    7.5
}

async fn generate_image(
    State(state): State<AppState>,
    Json(payload): Json<GenerateRequest>,
) -> impl axum::response::IntoResponse {
    if payload.prompt.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Prompt cannot be empty" })),
        )
            .into_response();
    }

    // Pick provider/model
    let provider_key = payload
        .model
        .clone()
        .unwrap_or_else(|| state.config.default_provider.clone());
    let provider_config = match state.config.get_provider(&provider_key) {
        Some(p) => p,
        None => return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": format!("Model/provider not found: {}", provider_key) })),
        )
        .into_response(),
    };

    // Instantiate model client
    // For now, we only support HF models via Axum
    if provider_config.kind != "hf_api" {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": format!("Provider type {} not yet supported via API", provider_config.kind) })),
        )
        .into_response();
    }

    let model =
        match HfImageModel::new(provider_config) {
            Ok(m) => m,
            Err(e) => return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("Failed to initialize model: {}", e) })),
            )
                .into_response(),
        };

    let img_config = ImageConfig {
        prompt: payload.prompt,
        negative_prompt: payload.negative_prompt,
        width: payload.width,
        height: payload.height,
        steps: payload.steps,
        guidance_scale: payload.guidance_scale,
        seed: payload.seed,
    };

    use higgsfield_alternative::Model;
    // Generate via model (submits job)
    match model.generate_image(&img_config).await {
        Ok(job) => {
            let job_id = job.id().to_string();
            // Submit to queue
            let _ = state.queue.submit_image_job(job.clone());

            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "job_id": job_id,
                    "status": "queued"
                })),
            )
                .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    use higgsfield_alternative::Model;

    // Find the job in the queue
    let job = match state.queue.get_image_job(&id) {
        Ok(j) => j,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "Job not found" })),
            )
                .into_response()
        }
    };

    // Try to poll the default model for status update
    let default_provider = state.config.get_default_provider();
    if let Some(provider) = default_provider {
        if provider.enabled.unwrap_or(true) {
            if let Ok(model) = HfImageModel::new(provider) {
                // Poll the HF API for status update
                match model.poll_job(&job).await {
                    Ok(status) => {
                        // Update the job status in the queue
                        let _ = state.queue.update_status(&id, status, 1.0).ok();
                    }
                    Err(_) => {}
                }
            }
        }
    }

    // Return the (possibly updated) job
    (StatusCode::Ok, Json(job.to_json())).into_response()
}

async fn list_jobs(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let jobs = state.queue.list_jobs();
    let json_jobs: Vec<_> = jobs.iter().map(|j| j.to_json()).collect();
    Json(serde_json::json!({
        "jobs": json_jobs
    }))
}

// Ensure IntoResponse is implemented for generate_image return types
use axum::response::IntoResponse;
