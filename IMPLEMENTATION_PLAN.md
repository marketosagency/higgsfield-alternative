# Higgsfield AI Alternative - Technical Implementation Plan

## Project Overview

A production-oriented AI creative platform with Rust backend and Next.js frontend, inspired by Higgsfield AI's capabilities but built with modular architecture, secure API key handling, and integrations with free/low-cost inference providers.

**Primary Goal:** Build a complete AI creative production platform with image generation, video generation, face/character swap, and background removal — all with real model integrations and proper job tracking.

---

## 1. Architecture Overview

### 1.1 Rust Backend (`higgsfield-alternative` crate)

The Rust crate provides:

- **AI Model Abstraction Layer**: Trait-based model interface supporting multiple providers (HuggingFace, Replicate, etc.)
- **Job Queue System**: Async job tracking with status polling, progress websockets, and history
- **Configuration Management**: Secure API key storage, model routing, price tracking
- **Core Generators**: Image generation (text-to-image, image-to-image), video generation pipeline
- **Utility Tools**: Background removal, face swap, character consistency

### 1.2 Next.js Frontend (`higgsfield-web` app)

The React frontend provides:

- **Modern UI**: Premium creative interface inspired by Higgsfield's usability
- **Workflow Editor**: Node-based canvas for chaining models (Keyframes-like system)
- **Job Dashboard**: Real-time progress tracking, history, and results management
- **API Key Management**: Secure storage and rotation
- **Responsive Design**: Mobile-first, dark/light mode support

### 1.3 Communication

- **HTTP/RPC**: REST endpoints for job submission and status checking
- **WebSockets**: Real-time progress updates
- **JSON API**: Type-safe request/response schemas

---

## 2. Rust Backend Implementation Plan

### 2.1 Core Model Trait (Phase 1)

```rust
// src/models/trait.rs
pub trait Model: Send + Sync {
    fn name(&self) -> &str;
    fn generate_image(&self, config: &ImageConfig) -> ImageJob;
    fn generate_video(&self, config: &VideoConfig) -> VideoJob;
    fn context_window(&self) -> usize;
    fn cost_per_token(&self) -> (f64, f64); // input, output
    fn is_local(&self) -> bool;
}
```

### 2.2 Provider Implementations (Phase 2-3)

| Provider | Crate | API Type | Free Tier |
|----------|-------|----------|-----------|
| HuggingFace | `huggingface` | Text-to-image (Stable Diffusion) | Yes, limited |
| Replicate | `replicate` | Image/Video generation | $5 trial |
| DeepInfra | `deepinfra` | Various models | $5 trial |
| Stable Diffusion WebUI | `sdxl` | Local via HTTP | Free (self-hosted) |

### 2.3 Job Queue System (Phase 1)

```rust
// src/job/mod.rs
pub struct ImageJob {
    pub id: String,
    pub status: JobStatus,
    pub progress: f32,          // 0.0 - 1.0
    pub result: Option<ImageResult>,
    pub created_at: std::time::Instant,
    pub started_at: Option<std::time::Instant>,
    pub completed_at: Option<std::time::Instant>,
    pub error: Option<String>,
    pub provider: String,
    pub model: String,
    pub config: ImageConfig,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobStatus {
    Queued,
    Processing,
    Completed,
    Failed,
    Cancelled,
}

pub struct JobQueue {
    // In-memory or Redis-backed
    jobs: BTreeMap<String, ImageJob>,
    sender: Option<mpsc::Sender<ImageJob>>,
}
```

### 2.4 Configuration & API Keys (Phase 1)

```toml
# config/higgsfield.toml
[[providers]]
name = "huggingface"
kind = "hf_api"
api_key = "${HF_API_KEY}"
base_url = "https://api-inference.huggingface.co/models"
enabled = true
price_input_per_mtok = 0.0
price_output_per_mtok = 0.0

[[providers]]
name = "replicate"
kind = "replicate_api"
api_key = "${REPLICATE_API_KEY}"
base_url = "https://api.replicate.com/v1"
enabled = true
price_input_per_mtok = 0.0
price_output_per_mtok = 0.03
```

### 2.5 Image Generation Implementation

**Text-to-Image (HuggingFace Inference API):**

```rust
// src/models/hf_image.rs
pub struct HfImageModel {
    pub name: String,
    pub api_key: String,
    pub endpoint: String,  // e.g., "stabilityai/stable-diffusion-xl-base-1.0"
}

impl Model for HfImageModel {
    fn generate_image(&self, config: &ImageConfig) -> ImageJob {
        let job = ImageJob::new(config.clone(), self.name());
        // Spawn async task to poll HF API
        tokio::spawn(self.poll_job(job.clone()));
        job
    }
    
    async fn poll_job(&self, mut job: ImageJob) {
        // Poll /poll endpoint every 2s until completed
        // Update job.status and job.progress
        // On completion, decode base64 result
    }
}
```

**Image-to-Image:**

Same flow with `config.negative_prompt` and optional `config.seed` conditioning.

### 2.6 Video Generation Pipeline

**Frame-by-Frame Generation:**

```rust
// src/models/hf_video.rs
pub struct HfVideoModel {
    pub name: String,
    pub api_key: String,
}

impl Model for HfVideoModel {
    fn generate_video(&self, config: &VideoConfig) -> VideoJob {
        let job = VideoJob::new(config.clone(), self.name());
        // Generate keyframes, then interpolate
        tokio::spawn(self.poll_video_job(job.clone()));
        job
    }
    
    async fn poll_video_job(&self, mut job: VideoJob) {
        // Submit to Replicate/HF video endpoint
        // Poll for completion
        // Return assembled video URL/bytes
    }
}
```

**Keyframes System:**

Node-based workflow where each node can:
- Generate an image frame
- Apply transformations (zoom, pan, warp)
- Add effects (color grading, lens effects)
- Output to next node in sequence

---

## 3. Next.js Frontend Implementation Plan

### 3.1 Project Structure

```
higgsfield-web/
├── app/                    # Next.js 13+ App Router
│   ├── page.tsx            # Home/dashboard
│   ├── generate/           # Image generation page
│   ├── video/              # Video generation page
│   ├── tools/              # Face swap, background removal
│   └── workspace/          # Node-based workflow editor
├── components/
│   ├── ui/                 # shadcn-ui components
│   ├── editor/             # Canvas/flow editor
│   ├── dashboard/          # Job tracking UI
│   └── forms/              # Input forms
├── lib/
│   ├── api/                # API client (fetch + retry)
│   ├── websocket/          # Progress WS client
│   └── types/              # Shared TypeScript types
├── types/
│   ├── models.ts           # Model config types
│   ├── job.ts              # Job status types
│   └── workspace.ts        # Workflow node types
├── styles/
│   ├── globals.css         # Tailwind + custom
│   └── dark.css            # Dark mode
└── prisma/                 # Optional: job history DB
```

### 3.2 API Client

```typescript
// lib/api/client.ts
export interface ApiResponse<T> {
    success: boolean;
    data?: T;
    error?: {
        code: string;
        message: string;
        details?: unknown;
    };
    meta?: {
        request_id: string;
        execution_time_ms: number;
    };
}

export class HiggsApiClient {
    private baseUrl: string;
    private apiKey: string;
    
    constructor(baseUrl: string, apiKey: string) {
        this.baseUrl = baseUrl;
        this.apiKey = apiKey;
    }
    
    async submitJob<T>(endpoint: string, payload: object): Promise<ApiResponse<{ id: string }>> {
        const response = await fetch(`${this.baseUrl}/api/${endpoint}`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                'x-api-key': this.apiKey,
            },
            body: JSON.stringify(payload),
        });
        
        return response.json();
    }
    
    async checkJobStatus(jobId: string): Promise<ApiResponse<JobStatus>> {
        const response = await fetch(`${this.baseUrl}/api/jobs/${jobId}`, {
            method: 'GET',
            headers: {
                'x-api-key': this.apiKey,
            },
        });
        
        return response.json();
    }
    
    async downloadResult(jobId: string, resultType: 'image' | 'video'): Promise<Blob> {
        const response = await fetch(`${this.baseUrl}/api/jobs/${jobId}/result`, {
            method: 'GET',
            headers: {
                'x-api-key': this.apiKey,
                'Accept': resultType === 'image' ? 'image/*' : 'video/mp4',
            },
        });
        
        return response.blob();
    }
}
```

### 3.3 WebSocket Progress

```typescript
// lib/websocket/progress.ts
export type JobProgressEvent =
    | { type: 'queued'; jobId: string }
    | { type: 'processing'; jobId: string; progress: number }
    | { type: 'completed'; jobId: string; result: JobResult }
    | { type: 'failed'; jobId: string; error: string }
    | { type: 'canceled'; jobId: string };

export class ProgressWebSocket {
    private ws: WebSocket | null = null;
    private jobId: string;
    private onMessage: ((event: JobProgressEvent) => void) | null = null;
    
    connect(jobId: string) {
        this.jobId = jobId;
        this.ws = new WebSocket(`wss://${window.location.host}/api/jobs/${jobId}/ws`);
        
        this.ws.onmessage = (event) => {
            const data = JSON.parse(event.data) as JobProgressEvent;
            this.onMessage?.(data);
        };
    }
    
    onProgress(cb: (event: JobProgressEvent) => void) {
        this.onMessage = cb;
    }
}
```

### 3.4 Workflow/Node Editor

**Keyframes-inspired node system:**

```
+---------------------+       +---------------------+
|  Image Generate     | ----> |  Face Swap          |
|   (Text → Image)    |       |   (Identity Preserv)|
+---------------------+       +---------------------+
         ^                             |
         |                             v
+---------------------+       +---------------------+
|   Background Rem    | <---  |  Character Consist  |
|   (Remove BG)       |       |   (Across Images)   |
+---------------------+       +---------------------+
```

**Technical choices:**
- **React Flow** or **Flowbite** for node editor
- Each node has: type, input(s), output(s), configurable parameters
- Wires connect output ports to input ports
- Save/load workflow as JSON

### 3.5 Pages

**Dashboard:** Job list with status, progress bars, history, retry/cancel actions

**Image Generation:**
- Prompt input + negative prompt
- Model selector (dropdown of available providers)
- Settings: steps, guidance scale, seed, width/height
- Real-time progress via WebSocket
- Result display (image preview, download)

**Video Generation:**
- Prompt + duration + fps
- Model selector
- Camera controls: lens config, shot number
- Keyframe editor (or sequential prompt input)
- Progress tracking

**Tools:**
- Background removal: upload image → process → download
- Face swap: source face + target image → result

---

## 4. Security & Best Practices

### 4.1 API Key Management

```
✓ Client never sees raw API keys
✓ Keys stored in encrypted browser storage (window.localStorage with encryption)
✓ Backend proxy routes all AI requests
✓ Keys rotated regularly via admin UI
✓ Rate limiting per key at backend level
✓ Keys can be disabled/revoked per-provider
✓ No keys committed to source code or git
```

**Configuration:**
```toml
# Backend .env (never committed)
HF_API_KEY=sk-...
REPLICATE_API_KEY=r8-...
```

### 4.2 Rate Limiting & Spending Limits

- Per-backend requests/minute configurable
- Per-conversation spending limit (R5.3 pattern from Craft Anything)
- Automatic backoff on 429 responses
- Queue overflow handling (reject new jobs or wait)

### 4.3 Error Handling

| Error Type | HTTP | User Message | Remediation |
|------------|------|-------------|-------------|
| 401 Unauthorized | 401 | "Invalid API key. Please check your keys and try again." | Add/verify API key |
| 429 Rate Limit | 429 | "Rate limit exceeded. Try again in {n} seconds." | Wait or use different key |
| 500 Model Error | 500 | "Model temporarily unavailable. Try again." | Switch model or wait |
| 400 Bad Request | 400 | "Invalid parameters. Check your settings." | Review configuration |
| Timeout | - | "Generation took too long. Your job has been queued." | Check status, retry |

### 4.4 Prompt Sanitization

- Escape HTML special characters in prompts
- Validate dimensions are positive integers
- Clamp guidance scale to reasonable range (1-20)
- Reject absurdly large dimensions (>4096)

---

## 5. Implementation Roadmap

### Phase 1: Foundation (Weeks 1-2)
- [ ] Rust crate restructuring with proper module organization
- [ ] Model trait definition and HuggingFace provider
- [ ] Job queue system (in-memory + Redis optional)
- [ ] Next.js project scaffolding with TailwindCSS
- [ ] API client and basic routing
- [ ] Configuration management with .env

### Phase 2: Image Generation (Weeks 3-4)
- [ ] Text-to-image via HuggingFace Inference API
- [ ] Image-to-image with optional conditioning
- [ ] Seed reproducibility
- [ ] Progress WebSocket support
- [ ] Image generation UI page
- [ ] Basic unit tests for Rust models

### Phase 3: Video Generation (Weeks 5-6)
- [ ] Video generation via Replicate (Lumina, Hunyuan, or similar)
- [ ] Keyframe/shot management UI
- [ ] Camera lens configuration controls
- [ ] Video progress tracking
- [ ] Result playback in UI

### Phase 4: Creative Tools (Weeks 7-8)
- [ ] Background removal (HuggingFace or internal model)
- [ ] Face swap implementation
- [ ] Character consistency across images
- [ ] Tool pages with file upload/download

### Phase 5: Workflow Editor (Weeks 9-10)
- [ ] Node-based canvas (React Flow)
- [ ] Save/load workflow JSON
- [ ] Chain multiple models/steps
- [ ] Execute workflow from UI

### Phase 6: Polish & Release (Weeks 11-12)
- [ ] Documentation (README, API docs, usage guides)
- [ ] Security audit (no keys in frontend, encryption review)
- [ ] Performance optimization
- [ ] Multi-language support (i18n)
- [ ] Beta release

---

## 6. Testing Strategy

### 6.1 Rust Tests

```rust
// tests/image_model_test.rs
#[cfg(test)]
mod tests {
    use super::*;
    use ImageConfig::default();
    
    #[test]
    fn image_config_has_defaults() {
        let cfg = ImageConfig::default();
        assert_eq!(cfg.model, SoulModel::Soul2_0);
        assert_eq!(cfg.width, 1024);
        assert_eq!(cfg.steps, 20);
        assert_eq!(cfg.guidance_scale, 7.5);
    }
    
    #[test]
    fn soul_model_equality() {
        assert_eq!(SoulModel::Soul2_0, SoulModel::Soul2_0);
        assert_ne!(SoulModel::Soul2_0, SoulModel::SoulCinema);
    }
}
```

### 6.2 Integration Tests (mocked)

- Test model job creation without actual API calls
- Test job status polling logic
- Test error handling for various HTTP status codes
- Test configuration deserialization

### 6.3 Frontend Tests

- Unit tests for API client
- WebSocket connection handling tests
- Component tests for forms and displays
- End-to-end tests with mocked backend

### 6.4 Security Tests

- Verify no API keys in compiled frontend bundle
- Test encrypted storage usage
- Test CORS and header handling
- Test rate limit scenarios

---

## 7. Dependencies

### Rust (Cargo.toml)

```toml
[dependencies]
thiserror = "1.0"
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.38", features = ["full"] }
tracing = "0.1"
tracing-subscriber = "0.3"
reqwest = { version = "0.12", features = ["json"] }
base64 = "0.21"
serde_json = "1.0"
sha2 = "0.10"     // For API key encryption
rustc-hex = "2.3"  // For hex encoding
```

**Model provider crates (optional):**
- `huggingface`: HF Inference API client
- `replicate`: Replicate API client  
- `tracing-opentelemetry`: Observability

### Next.js (package.json)

```json
{
  "dependencies": {
    "next": "14.2.0",
    "react": "18.3.0",
    "react-dom": "18.3.0",
    "tailwindcss": "3.4.0",
    "class-variance-authority": "0.7.0",
    "lucide-react": "0.453.0",
    "react-resizable": "3.0.5",
    "axios": "1.7.2",
    "zustand": "4.5.5",
    "date-fns": "3.6.0"
  },
  "devDependencies": {
    "typescript": "5.5.3",
    "eslint": "8.58.0",
    "prettier": "3.3.0",
    "@testing-library/react": "15.0.8",
    "@testing-library/jest": "28.0.1",
    "playwright": "1.45.0"
  }
}
```

**Frontend packages:**
- `react-flow` or custom canvas for workflow editor
- `framer-motion` for animations
- `clsx`/`tailwind-merge` for class management

---

## 8. API Specification

### 8.1 Backend HTTP API

```
POST   /api/v1/auth          → 200 { api_key_encrypted }
GET    /api/v1/models        → 200 [{ id, name, kind, local, price_input, price_output }]
POST   /api/v1/jobs          → 202 { job_id, status: "queued" }
GET    /api/v1/jobs/{id}     → 200 { job_id, status, progress, result?, error? }
WS     /api/v1/jobs/{id}/ws  → stream { type, progress, result, error }
GET    /api/v1/files/{id}    → 200 { blob }
POST   /api/v1/config        → 200 { configured_providers }
POST   /api/v1/config        → 400 { validation_errors }
```

### 8.2 Request/Response Models

**Submit Image Generation:**

```json
POST /api/v1/jobs
{
  "provider": "huggingface",
  "model": "stabilityai/stable-diffusion-xl-base-1.0", 
  "prompt": "a cinematic shot of a futuristic city at night",
  "negative_prompt": "blurry, low quality",
  "config": {
    "width": 1024,
    "height": 1024,
    "steps": 20,
    "guidance_scale": 7.5,
    "seed": 42
  }
}
```

**Submit Video Generation:**

```json
POST /api/v1/jobs
{
  "provider": "replicate",
  "model": "luma/luma-dream-machine",
  "prompt": "a slow zoom across a mountain landscape",
  "config": {
    "duration": 5.0,
    "fps": 24,
    "width": 1920,
    "height": 1080,
    "num_shots": 1,
    "guidance_scale": 7.5
  }
}
```

**Check Job Status:**

```json
GET /api/v1/jobs/{job_id}
{
  "job_id": "j-abc123",
  "status": "processing",
  "progress": 0.45,
  "result": null,
  "error": null
}
```

**WebSocket Messages:**

```json
{"type": "processing", "progress": 0.45}
{"type": "completed", "progress": 1.0, "result": {"type": "image", "url": "..."}}
{"type": "failed", "progress": 0.8, "error": "Model overloaded"}
```

---

## 9. Migration & Deployment

### 9.1 Environment Setup

```
# .env (backend, never committed)
HF_API_KEY=sk-...
REPLICATE_API_KEY=r8-...
NEXTAUTH_URL=https://higgsfield.example.com
DATABASE_URL=postgresql://...
REDIS_URL=redis://...

# .env.local (frontend, committed but not to prod)
NEXT_PUBLIC_API_URL=https://api.higgsfield.example.com
NEXT_PUBLIC_WS_URL=wss://api.higgsfield.example.com
```

### 9.2 Docker Deployment

```dockerfile
# Backend
FROM rust:1-slim AS builder
WORKDIR /usr/src/higgsfield
COPY ./
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
COPY --from=builder /usr/src/higgsfield/target/release/higgsfield-alternative /usr/local/bin/
ENTRYPOINT ["higgsfield-alternative"]

# Frontend
FROM node:20-alpine AS frontend
WORKDIR /app
COPY higgsfield-web/ .
RUN npm install
RUN npm run build
FROM nginx:alpine AS production
COPY --from=frontend /app/.next/standalone /usr/share/nginx/html
COPY --from=frontend /app/public /usr/share/nginx/html
EXPOSE 80
```

### 9.3 Production Checklist

- [ ] All API keys in environment variables, never in source
- [ ] HTTPS everywhere (TLS configured)
- [ ] Rate limiting middleware enabled
- [ ] CORS restricted to approved origins
- [ ] Error messages don't leak internal details
- [ ] Logging configured (structured, masked secrets)
- [ ] Database migrations tested
- [ ] Backup strategy for job history
- [ ] Monitoring/alerting for job failures
- [ ] Domain SSL certificates
- [ ] CDN configuration (if using static assets)

---

## 10. Risks & Mitigations

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| HuggingFace API changes break integration | Medium | Medium | Abstract behind trait; update when API changes; add deprecation warnings |
| Replicate costs exceed budget | High | High | Configurable spending limits; per-job cost estimation; free-tier-first approach |
| Model generation failures | Medium | High | Retry with exponential backoff; fallback to next model in chain; user-visible error messages |
| API key leakage | Low | Critical | Never commit keys; encrypted storage; backend-only key usage; regular rotation |
| WebSocket connection drops | Medium | Medium | Auto-reconnect with exponential backoff; fall back to polling |
| Node editor complex bugs | Medium | Medium | Start simple; iterate based on user feedback; use established library (React Flow) |
| Free tier limits unexpectedly low | Medium | Medium | Multiple provider support; graceful degradation; user notification when approaching limits |

---

## 11. Success Metrics

- ✅ Image generation works with at least one free provider (HuggingFace SDXL)
- ✅ Video generation works with at least one provider (Replicate or similar)
- ✅ Background removal functional
- ✅ Face swap functional
- ✅ Job progress tracking via WebSocket (95%+ success rate)
- ✅ API keys never exposed in frontend bundle
- ✅ Configuration persisted across sessions
- ✅ Basic unit test coverage ≥ 80% for Rust crate
- ✅ Frontend accessible on mobile and desktop
- ✅ Dark mode support
- ✅ Documentation complete (README, API docs, deployment guide)

---

## 12. Next Immediate Steps

Based on the audit, here is what to do first:

1. **Restructure the Rust crate** with proper module organization (models/, job/, config/, tools/)
2. **Implement the Model trait** with HuggingFace provider as the first concrete implementation
3. **Set up the Next.js project** with TailwindCSS and basic routing
4. **Create the API route structure** for job submission and status checking
5. **Build the initial Image Generation UI** (prompt input + model selector + progress)
6. **Write foundational tests** for Rust models and API client

Begin with Phase 1 Foundation tasks, then iterate through the roadmap incrementally. Each phase should have a working minimum viable feature before moving to the next.