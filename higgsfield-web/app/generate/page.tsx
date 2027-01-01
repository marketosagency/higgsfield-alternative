import Image from "next/image";
import { Loader } from "@heroicons/react/24/solid";
import { useState, useEffect, useRef } from "react";

interface Model {
  id: string;
  name: string;
  kind: string;
  local: boolean;
  price_input_per_mtok: number;
  price_output_per_mtok: number;
}

interface GenerationJob {
  id: string;
  status: "queued" | "processing" | "completed" | "failed";
  progress: number;
  prompt: string;
  created_at: number;
}

interface ImageGenerationResult {
  image_url: string;
  prompt: string;
  seed: number | null;
}

export default function ImageStudio() {
  const [models, setModels] = useState<Model[]>([]);
  const [jobs, setJobs] = useState<GenerationJob[]>([]);
  const [currentJob, setCurrentJob] = useState<GenerationJob | null>(null);
  const [isGenerating, setIsGenerating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<{ imageUrl: string } | null>(null);
  const [form, setForm] = useState({
    prompt: "",
    negativePrompt: "",
    aspectRatio: "square",
    width: 1024,
    height: 1024,
    steps: 20,
    guidanceScale: 7.5,
    selectedModel: models[0]?.id || "",
  });

  const formRef = useRef<HTMLFormElement>(null);

  useEffect(() => {
    fetchModels();
    fetchJobs();
  }, []);

  const fetchModels = async () => {
    try {
      const resp = await fetch("http://localhost:8080/api/models");
      const data = await resp.json();
      setModels(data.models || data);
    } catch (e) {
      console.error("Failed to fetch models:", e);
    }
  };

  const fetchJobs = async () => {
    try {
      const resp = await fetch("http://localhost:8080/api/jobs");
      const data = await resp.json();
      setJobs(data.jobs || []);
    } catch (e) {
      console.error("Failed to fetch jobs:", e);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setIsGenerating(true);
    setResult(null);

    try {
      const resp = await fetch("http://localhost:8080/api/generate", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          prompt: form.prompt,
          negative_prompt: form.negativePrompt,
          width: form.width,
          height: form.height,
          steps: form.steps,
          guidance_scale: form.guidanceScale,
          seed: null,
          model: form.selectedModel,
        }),
      });

      const data = await resp.json();

      if (resp.ok) {
        setCurrentJob({
          id: data.job_id || data.id || "",
          status: "queued",
          progress: 0,
          prompt: form.prompt,
          created_at: Date.now(),
        });
        setResult({ imageUrl: data.image_url || "" });
        fetchJobs();
      } else {
        setError(data.error || "Generation failed");
      }
    } catch (err) {
      setError("Failed to connect to backend. Is the server running on port 8080?");
    } finally {
      setIsGenerating(false);
    }
  };

  const checkJobStatus = useRef<number | null>(null);

  useEffect(() => {
    if (!currentJob?.id) return;

    checkJobStatus.current = window.setInterval(async () => {
      try {
        const resp = await fetch(
          `http://localhost:8080/api/jobs/${currentJob.id}`
        );
        const data = await resp.json();

        if (data.status === "completed" && result?.imageUrl) {
          window.clearInterval(checkJobStatus.current!);
          return;
        }

        setCurrentJob({
          ...currentJob,
          status: data.status,
          progress: data.progress ?? currentJob.progress,
        });
      } catch (err) {
        console.error("Job status check failed:", err);
      }
    }, 3000);

    return () => window.clearInterval(checkJobStatus.current!);
  }, [currentJob?.id]);

  if (isGenerating && result?.imageUrl) {
    return (
      <div className="min-h-screen bg-background p-6 md:p-8 flex items-center justify-center">
        <div className="rounded-xl bg-card p-8 text-center">
          <Loader className="h-16 w-16 mx-auto mb-4 animate-spin text-primary" />
          <p className="text-muted-foreground">Generating your image...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-background p-6 md:p-8">
      <header className="mb-8">
        <h1 className="text-4xl md:text-5xl font-bold text-primary">
          Higgsfield Alternative
        </h1>
        <p className="mt-2 text-muted-foreground">
          AI Creative Production Platform
        </p>
      </header>

      <main className="max-w-6xl mx-auto">
        <section className="mb-8">
          <div className="rounded-xl border p-6 bg-card">
            <h2 className="text-xl font-semibold text-primary mb-4">
              Image Studio
            </h2>

            <form
              ref={formRef}
              onSubmit={handleSubmit}
              className="space-y-4"
            >
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-2">
                  Prompt
                </label>
                <textarea
                  value={form.prompt}
                  onChange={(e) =>
                    setForm(({ prompt }) => ({ ...prompt, [e.target.name]: e.target.value }))
                  }
                  className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent resize-none min-h-[120px]"
                  placeholder="A cinematic shot of a futuristic city at night"
                  rows={4}
                  name="prompt"
                />
              </div>

              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Negative Prompt
                  </label>
                  <textarea
                    value={form.negativePrompt}
                    onChange={(e) =>
                      setForm(({ negativePrompt }) => ({
                        ...negativePrompt,
                        [e.target.name]: e.target.value,
                      }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent resize-none min-h-[80px]"
                    placeholder="blurry, low quality"
                    rows={3}
                    name="negative_prompt"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Model
                  </label>
                  <select
                    value={form.selectedModel}
                    onChange={(e) =>
                      setForm(({ selectedModel }) => ({
                        ...selectedModel,
                        [e.target.name]: e.target.value,
                      }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                  >
                    <option value="">Select a model</option>
                    {models.map((m) => (
                      <option key={m.id} value={m.id}>
                        {m.name}
                      </option>
                    ))}
                  </select>
                </div>
              </div>

              <div className="grid grid-cols-3 gap-4">
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Width
                  </label>
                  <input
                    type="number"
                    value={form.width}
                    onChange={(e) =>
                      setForm(({ width }) => ({ ...width, [e.target.name]: Number(e.target.value) }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus-border-transparent"
                    min="256"
                    max="2048"
                    step="64"
                    name="width"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Height
                  </label>
                  <input
                    type="number"
                    value={form.height}
                    onChange={(e) =>
                      setForm(({ height }) => ({ ...height, [e.target.name]: Number(e.target.value) }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus-border-transparent"
                    min="256"
                    max="2048"
                    step="64"
                    name="height"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Steps
                  </label>
                  <input
                    type="number"
                    value={form.steps}
                    onChange={(e) =>
                      setForm(({ steps }) => ({ ...steps, [e.target.name]: Number(e.target.value) }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus-border-transparent"
                    min="1"
                    max="150"
                    step="1"
                    name="steps"
                  />
                </div>
              </div>

              <div className="grid grid-cols-3 gap-4">
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Guidance Scale
                  </label>
                  <input
                    type="number"
                    value={form.guidanceScale}
                    onChange={(e) =>
                      setForm(({ guidanceScale }) => ({
                        ...guidanceScale,
                        [e.target.name]: Number(e.target.value),
                      }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus-border-transparent"
                    min="1"
                    max="20"
                    step="0.1"
                    name="guidanceScale"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Seed
                  </label>
                  <input
                    type="number"
                    value={form.seed ?? ""}
                    onChange={(e) =>
                      setForm(({ seed }) => ({
                        ...seed,
                        [e.target.name]: seed === "" ? null : Number(e.target.value),
                      }))
                    }
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus-border-transparent"
                    min="0"
                    step="1"
                    name="seed"
                  />
                </div>
              </div>

              <button
                type="submit"
                disabled={isGenerating}
                className="w-full rounded-xl bg-primary py-3 px-4 font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                {isGenerating ? "Generating..." : "Generate Image"}
              </button>
            </form>
          </div>
        </section>

        <section>
          <div className="rounded-xl border p-6 bg-card">
            <h2 className="text-xl font-semibold text-primary mb-4">
              Generation History
            </h2>
            <div className="space-y-3" id="jobs-list">
              {jobs.length === 0 && (
                <p className="text-muted-foreground text-sm">
                  No generations yet
                </p>
              )}
              {jobs.map((job) => (
                <div key={job.id} className="p-3 rounded border">
                  <div className="flex justify-between items-start">
                    <span className="text-sm text-muted-foreground">
                      {job.prompt.substring(0, 40)}{job.prompt.length > 40 && "..."}
                    </span>
                    <span className="text-xs font-medium">
                      {job.status}
                    </span>
                  </div>
                  <div className="mt-1 h-2 rounded-full bg-muted" style={{ width: `${job.progress * 100}%` }}>
                    <div className="h-full rounded-full bg-primary" style={{ width: `${job.progress * 100}%` }} />
                  </div>
                </div>
              ))}
            </div>
          </div>
        </section>
      </main>
    </div>
  );
}