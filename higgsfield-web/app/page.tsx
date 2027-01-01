import Image from "next/image";
import { Loader } from "@heroicons/react/24/solid";

export default function HomePage() {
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
        <section className="grid md:grid-cols-2 gap-6">
          <div className="rounded-xl border p-6 bg-card">
            <h2 className="text-xl font-semibold text-primary mb-4">
              Image Studio
            </h2>
            <p className="text-muted-foreground mb-4">
              Generate images with AI models
            </p>

            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-muted-foreground mb-2">
                  Prompt
                </label>
                <textarea
                  id="prompt"
                  className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent resize-none min-h-[120px]"
                  placeholder="A cinematic shot of a futuristic city at night"
                  rows={4}
                />
              </div>

              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Negative Prompt
                  </label>
                  <textarea
                    id="negative-prompt"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent resize-none min-h-[80px]"
                    placeholder="blurry, low quality"
                    rows={3}
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Aspect Ratio
                  </label>
                  <select
                    id="aspect-ratio"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                  >
                    <option value="square">Square (1:1)</option>
                    <option value="portrait">Portrait (2:3)</option>
                    <option value="landscape">Landscape (3:2)</option>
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
                    id="width"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                    value="1024"
                    min="256"
                    max="2048"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Height
                  </label>
                  <input
                    type="number"
                    id="height"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                    value="1024"
                    min="256"
                    max="2048"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Steps
                  </label>
                  <input
                    type="number"
                    id="steps"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                    value="20"
                    min="1"
                    max="150"
                  />
                </div>
              </div>

              <div className="grid grid-cols-3 gap-4">
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Guidance
                  </label>
                  <input
                    type="number"
                    id="guidance"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                    value="7.5"
                    min="1"
                    max="20"
                    step="0.1"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Seed
                  </label>
                  <input
                    type="number"
                    id="seed"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                    value={null}
                    min="0"
                    step="1"
                    disabled
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-muted-foreground mb-2">
                    Model
                  </label>
                  <select
                    id="model-select"
                    className="w-full rounded-xl border p-3 focus:ring-2 focus:ring-accent focus:border-transparent"
                  >
                    <option value="hf_sdxl">HuggingFace SDXL</option>
                  </select>
                </div>
              </div>

              <button
                id="generate-btn"
                className="w-full rounded-xl bg-primary py-3 px-4 font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                Generate Image
              </button>
            </div>
          </div>

          <div className="rounded-xl border p-6 bg-card">
            <h2 className="text-xl font-semibold text-primary mb-4">
              Generation History
            </h2>
            <div id="history" className="h-64 overflow-y-auto space-y-4">
              <p className="text-muted-foreground text-sm">
                No generations yet
              </p>
            </div>
          </div>
        </section>
      </main>
    </div>
  );
}