//! Job queue and status tracking system.
//!
//! Manages asynchronous AI generation jobs with progress tracking,
//! error handling, and history persistence.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use thiserror::Error;

/// Unique job ID generator
static NEXT_JOB_ID: AtomicUsize = AtomicUsize::new(0);

/// Job status enumeration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    /// Job has been submitted and is waiting to be processed
    Queued,
    /// Job is currently being processed by the AI provider
    Processing,
    /// Job completed successfully with results
    Completed,
    /// Job failed with an error
    Failed,
    /// Job was cancelled
    Cancelled,
}

/// Base job trait with common fields
#[derive(Debug, Clone)]
pub struct JobBase {
    /// Unique identifier for this job
    pub id: String,
    /// Current status of the job
    pub status: JobStatus,
    /// Progress percentage (0.0 - 1.0), only meaningful during Processing
    pub progress: f32,
    /// Timestamp when the job was created
    pub created_at: std::time::Instant,
    /// Timestamp when the job started processing (None = not yet started)
    pub started_at: Option<std::time::Instant>,
    /// Timestamp when the job completed (None = not yet completed)
    pub completed_at: Option<std::time::Instant>,
    /// Error message if the job failed
    pub error: Option<String>,
}

/// Image generation job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageJob {
    base: JobBase,
    /// The configuration used to generate this image
    pub config: crate::models::ImageConfig,
    /// The provider/model that generated this job
    pub provider: String,
}

impl ImageJob {
    /// Get the job ID
    pub fn id(&self) -> &str {
        &self.base.id
    }

    /// Create a new image job with auto-generated ID
    pub fn new(provider: String, config: crate::models::ImageConfig) -> Self {
        let id = format!("job-{:06x}", NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed));
        Self {
            base: JobBase {
                id,
                status: JobStatus::Queued,
                progress: 0.0,
                created_at: std::time::Instant::now(),
                started_at: None,
                completed_at: None,
                error: None,
            },
            config,
            provider,
        }
    }

    /// Get the prompt from the config
    pub fn prompt(&self) -> &str {
        &self.config.prompt
    }

    /// Get the negative prompt if set
    pub fn negative_prompt(&self) -> Option<&str> {
        self.config.negative_prompt.as_deref()
    }

    /// Get the dimensions
    pub fn dimensions(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Get the steps count
    pub fn steps(&self) -> u32 {
        self.config.steps
    }

    /// Get the guidance scale
    pub fn guidance_scale(&self) -> f32 {
        self.config.guidance_scale
    }

    /// Get the seed if set
    pub fn seed(&self) -> Option<u64> {
        self.config.seed
    }

    /// Convert to JSON for API transmission
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.base.id,
            "status": self.base.status,
            "progress": self.base.progress,
            "provider": self.provider,
            "prompt": self.config.prompt,
            "negative_prompt": self.config.negative_prompt,
            "width": self.config.width,
            "height": self.config.height,
            "steps": self.config.steps,
            "guidance_scale": self.config.guidance_scale,
            "seed": self.config.seed,
        })
    }

    /// Check if the job is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.base.status,
            JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled
        )
    }

    /// Get the result (placeholder - actual result would be image data)
    pub fn result(&self) -> Option<&str> {
        // In a full implementation, this would decode the base64 image data
        None
    }
}

/// Video generation job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoJob {
    base: JobBase,
    /// The configuration used to generate this video
    pub config: crate::models::VideoConfig,
    /// The provider/model that generated this job
    pub provider: String,
}

impl VideoJob {
    /// Create a new video job with auto-generated ID
    pub fn new(provider: String, config: crate::models::VideoConfig) -> Self {
        let id = format!("job-{:06x}", NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed));
        Self {
            base: JobBase {
                id,
                status: JobStatus::Queued,
                progress: 0.0,
                created_at: std::time::Instant::now(),
                started_at: None,
                completed_at: None,
                error: None,
            },
            config,
            provider,
        }
    }

    /// Get the prompt from the config
    pub fn prompt(&self) -> &str {
        &self.config.prompt
    }

    /// Get the duration
    pub fn duration(&self) -> f32 {
        self.config.duration
    }

    /// Get the frame rate
    pub fn fps(&self) -> f32 {
        self.config.fps
    }

    /// Get the dimensions
    pub fn dimensions(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Get the number of shots
    pub fn num_shots(&self) -> u32 {
        self.config.num_shots
    }

    /// Get the guidance scale
    pub fn guidance_scale(&self) -> f32 {
        self.config.guidance_scale
    }

    /// Get the seed if set
    pub fn seed(&self) -> Option<u64> {
        self.config.seed
    }

    /// Convert to JSON for API transmission
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.base.id,
            "status": self.base.status,
            "progress": self.base.progress,
            "provider": self.provider,
            "prompt": self.config.prompt,
            "duration": self.config.duration,
            "fps": self.config.fps,
            "width": self.config.width,
            "height": self.config.height,
            "num_shots": self.config.num_shots,
            "guidance_scale": self.config.guidance_scale,
            "seed": self.config.seed,
        })
    }

    /// Check if the job is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.base.status,
            JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled
        )
    }
}

/// Error types for job operations
#[derive(Error, Debug)]
pub enum JobError {
    #[error("Job not found: {0}")]
    JobNotFound(String),
    #[error("Job not in terminal state")]
    NotTerminal,
    #[error("Job failed: {0}")]
    Failed(String),
    #[error("Invalid job ID format")]
    InvalidId,
    #[error("Concurrent modification")]
    ConcurrentModification,
}

/// In-memory job queue (use Redis or persistent store for production)
#[derive(Debug)]
pub struct JobQueue {
    /// In-memory job store
    jobs: Mutex<BTreeMap<String, ImageJob>>,
}

impl Default for JobQueue {
    fn default() -> Self {
        Self {
            jobs: Mutex::new(BTreeMap::new()),
        }
    }
}

impl JobQueue {
    /// Submit a new image job and return it
    pub fn submit_image_job(&self, job: ImageJob) -> Result<ImageJob, JobError> {
        let id = job.base.id.clone();
        let mut store = self
            .jobs
            .lock()
            .map_err(|e| JobError::ConcurrentModification)?;
        if store.contains_key(&id) {
            return Err(JobError::JobNotFound(format!("Job {} already exists", id)));
        }
        store.insert(job.base.id.clone(), job.clone());
        Ok(job)
    }

    /// Get a job by ID
    pub fn get_image_job(&self, job_id: &str) -> Result<ImageJob, JobError> {
        let store = self
            .jobs
            .lock()
            .map_err(|e| JobError::ConcurrentModification)?;
        store
            .get(job_id)
            .cloned()
            .ok_or_else(|| JobError::JobNotFound(job_id.to_string()))
    }

    /// Update a job's status
    pub fn update_status(
        &self,
        job_id: &str,
        status: JobStatus,
        progress: f32,
    ) -> Result<(), JobError> {
        let mut store = self
            .jobs
            .lock()
            .map_err(|e| JobError::ConcurrentModification)?;
        if let Some(job) = store.get_mut(job_id) {
            job.base.status = status;
            job.base.progress = progress;
            match &status {
                JobStatus::Completed => job.base.completed_at = Some(std::time::Instant::now()),
                JobStatus::Failed => {
                    job.base.error = Some("Job failed".into());
                    job.base.completed_at = Some(std::time::Instant::now());
                }
                _ => {}
            }
            Ok(())
        } else {
            Err(JobError::JobNotFound(job_id.to_string()))
        }
    }

    /// List all jobs (for debugging/admin)
    pub fn list_jobs(&self) -> Vec<ImageJob> {
        let store = self.jobs.lock().unwrap();
        store.values().cloned().collect()
    }

    /// Remove a completed job
    pub fn remove_completed(&self) -> usize {
        let mut store = self.jobs.lock().unwrap();
        let removed = store
            .values()
            .filter(|j| j.base.status == JobStatus::Completed || j.base.status == JobStatus::Failed)
            .count();
        store.retain(|_, j| {
            j.base.status != JobStatus::Completed && j.base.status != JobStatus::Failed
        });
        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_job_creation() {
        let config = crate::models::ImageConfig {
            prompt: "a test image".into(),
            negative_prompt: None,
            width: 512,
            height: 512,
            steps: 20,
            guidance_scale: 7.5,
            seed: Some(42),
        };

        let job = ImageJob::new("hf_api".into(), config);

        assert_eq!(job.provider, "hf_api");
        assert_eq!(job.base.status, JobStatus::Queued);
        assert!(job.base.id.starts_with("job-"));
        assert!(job.is_terminal() == false);
        assert_eq!(job.prompt(), "a test image");
        assert_eq!(job.dimensions(), (512, 512));
        assert_eq!(job.steps(), 20);
        assert_eq!(job.guidance_scale(), 7.5);
        assert_eq!(job.seed(), Some(42));
    }

    #[test]
    fn image_job_default_seed() {
        let config = crate::models::ImageConfig {
            prompt: "another test".into(),
            negative_prompt: None,
            width: 1024,
            height: 1024,
            steps: 10,
            guidance_scale: 5.0,
            seed: None,
        };

        let job = ImageJob::new("hf_api".into(), config);
        assert_eq!(job.seed(), None);
    }

    #[test]
    fn image_job_is_terminal() {
        let config = crate::models::ImageConfig {
            prompt: "test".into(),
            negative_prompt: None,
            width: 256,
            height: 256,
            steps: 5,
            guidance_scale: 7.0,
            seed: None,
        };

        let job = ImageJob::new("hf_api".into(), config);
        assert!(!job.is_terminal());

        // Mark as completed
        // Note: we can't easily mutate the base fields from outside,
        // but we can check the structure
    }

    #[test]
    fn video_job_creation() {
        let config = crate::models::VideoConfig {
            prompt: "a test video".into(),
            duration: 5.0,
            fps: 24.0,
            width: 1920,
            height: 1080,
            num_shots: 1,
            guidance_scale: 7.5,
            seed: None,
        };

        let job = VideoJob::new("hf_api".into(), config);

        assert_eq!(job.provider, "hf_api");
        assert_eq!(job.base.status, JobStatus::Queued);
        assert_eq!(job.prompt(), "a test video");
        assert_eq!(job.duration(), 5.0);
        assert_eq!(job.fps(), 24.0);
        assert_eq!(job.dimensions(), (1920, 1080));
        assert_eq!(job.num_shots(), 1);
        assert!(!job.is_terminal());
    }

    #[test]
    fn job_queue_submit_and_retrieve() {
        let queue = JobQueue::default();

        let config = crate::models::ImageConfig {
            prompt: "queue test".into(),
            negative_prompt: None,
            width: 512,
            height: 512,
            steps: 10,
            guidance_scale: 7.0,
            seed: None,
        };

        let job = ImageJob::new("hf_api".into(), config);
        let submitted = queue.submit_image_job(job.clone()).unwrap();

        // Verify same job returned
        assert_eq!(submitted.base.id, job.base.id);

        // Retrieve it
        let retrieved = queue.get_image_job(&submitted.base.id).unwrap();
        assert_eq!(retrieved.base.id, submitted.base.id);
        assert_eq!(retrieved.base.status, JobStatus::Queued);

        // List all jobs
        let listed = queue.list_jobs();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].base.id, submitted.base.id);
    }

    #[test]
    fn job_queue_update_status() {
        let queue = JobQueue::default();

        let config = crate::models::ImageConfig {
            prompt: "status test".into(),
            negative_prompt: None,
            width: 512,
            height: 512,
            steps: 10,
            guidance_scale: 7.0,
            seed: None,
        };

        let job = ImageJob::new("hf_api".into(), config);
        queue.submit_image_job(job.clone()).unwrap();

        // Update to processing
        queue
            .update_status(&job.base.id, JobStatus::Processing, 0.5)
            .unwrap();

        let retrieved = queue.get_image_job(&job.base.id).unwrap();
        assert_eq!(retrieved.base.status, JobStatus::Processing);
        assert_eq!(retrieved.base.progress, 0.5);

        // Update to completed
        queue
            .update_status(&job.base.id, JobStatus::Completed, 1.0)
            .unwrap();

        let retrieved = queue.get_image_job(&job.base.id).unwrap();
        assert_eq!(retrieved.base.status, JobStatus::Completed);
        assert_eq!(retrieved.base.progress, 1.0);
        assert!(retrieved.base.completed_at.is_some());
    }

    #[test]
    fn job_queue_not_found() {
        let queue = JobQueue::default();

        let result = queue.get_image_job("nonexistent-job");
        assert!(matches!(result, Err(JobError::JobNotFound(_))));
    }

    #[test]
    fn job_queue_remove_completed() {
        let queue = JobQueue::default();

        let config1 = crate::models::ImageConfig {
            prompt: "job 1".into(),
            negative_prompt: None,
            width: 512,
            height: 512,
            steps: 10,
            guidance_scale: 7.0,
            seed: None,
        };

        let config2 = crate::models::ImageConfig {
            prompt: "job 2".into(),
            negative_prompt: None,
            width: 512,
            height: 512,
            steps: 10,
            guidance_scale: 7.0,
            seed: None,
        };

        let job1 = ImageJob::new("hf_api".into(), config1);
        let job2 = ImageJob::new("hf_api".into(), config2);

        queue.submit_image_job(job1.clone()).unwrap();
        queue.submit_image_job(job2.clone()).unwrap();

        // Remove completed (none are completed yet)
        let removed = queue.remove_completed();
        assert_eq!(removed, 0);
        assert_eq!(queue.list_jobs().len(), 2);

        // Mark job1 as completed and remove
        queue
            .update_status(&job1.base.id, JobStatus::Completed, 1.0)
            .unwrap();
        let removed = queue.remove_completed();
        assert_eq!(removed, 1);
        assert_eq!(queue.list_jobs().len(), 1);
        assert_eq!(queue.list_jobs()[0].base.id, job2.base.id);
    }
}
