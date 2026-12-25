<script lang="ts">
  import { onDestroy } from "svelte";
  import { Monitor, Play } from "lucide-svelte";
  import type { GpuSanityResult } from "../types";

  interface Props {
    savedResult: GpuSanityResult | null;
    onSaveResult: (result: GpuSanityResult) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { savedResult, onSaveResult, onNotify }: Props = $props();

  let running = $state(false);
  let latest = $state<GpuSanityResult | null>(null);
  let liveFps = $state<number | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let rafId = 0;
  let aborted = false;

  const displayResult = $derived(latest ?? savedResult);

  function isSoftwareRenderer(name: string): boolean {
    const low = name.toLowerCase();
    return (
      low.includes("llvmpipe") ||
      low.includes("swiftshader") ||
      low.includes("softpipe") ||
      low.includes("basic render driver") ||
      low.includes("software")
    );
  }

  export async function runGpuCheck(): Promise<GpuSanityResult | null> {
    if (running) return null;
    running = true;
    aborted = false;
    liveFps = null;

    await new Promise((r) => setTimeout(r, 20));
    const canvas = canvasEl;
    if (!canvas) {
      running = false;
      return null;
    }

    const gl =
      canvas.getContext("webgl2", { antialias: false, preserveDrawingBuffer: false }) ??
      canvas.getContext("webgl", { antialias: false, preserveDrawingBuffer: false });

    if (!gl) {
      const res: GpuSanityResult = {
        renderer: "WebGL unavailable",
        avg_fps: 0,
        software_fallback: true,
        context_lost: false,
        gl_errors: 1,
        passed: false,
      };
      latest = res;
      onSaveResult(res);
      onNotify("WebGL 3D context could not be initialized", false);
      running = false;
      return res;
    }

    let renderer = String(gl.getParameter(gl.RENDERER) ?? "Unknown GPU");
    const dbg = gl.getExtension("WEBGL_debug_renderer_info");
    if (dbg) {
      const unmasked = gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL);
      if (typeof unmasked === "string" && unmasked.trim()) {
        renderer = unmasked.trim();
      }
    }

    let contextLost = false;
    const onLost = (e: Event) => {
      e.preventDefault();
      contextLost = true;
    };
    canvas.addEventListener("webglcontextlost", onLost);

    const vsSrc = `
      attribute vec2 a_pos;
      void main() { gl_Position = vec4(a_pos, 0.0, 1.0); }
    `;
    const fsSrc = `
      precision mediump float;
      uniform float u_t;
      uniform vec2 u_res;
      void main() {
        vec2 uv = gl_FragCoord.xy / u_res;
        float wave = 0.5 + 0.5 * sin(uv.x * 16.0 + u_t * 3.0) * cos(uv.y * 12.0 - u_t * 2.2);
        float rings = 0.5 + 0.5 * sin(length(uv - 0.5) * 28.0 - u_t * 4.0);
        float v = mix(wave, rings, 0.5);
        gl_FragColor = vec4(0.12 + 0.20 * v, 0.45 + 0.35 * v, 0.25 + 0.25 * rings, 1.0);
      }
    `;

    const compile = (type: number, src: string) => {
      const s = gl.createShader(type);
      if (!s) return null;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      return gl.getShaderParameter(s, gl.COMPILE_STATUS) ? s : null;
    };

    const vs = compile(gl.VERTEX_SHADER, vsSrc);
    const fs = compile(gl.FRAGMENT_SHADER, fsSrc);
    const prog = gl.createProgram();
    let glErrors = 0;

    if (vs && fs && prog) {
      gl.attachShader(prog, vs);
      gl.attachShader(prog, fs);
      gl.linkProgram(prog);
      gl.useProgram(prog);

      const buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(
        gl.ARRAY_BUFFER,
        new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
        gl.STATIC_DRAW,
      );
      const posLoc = gl.getAttribLocation(prog, "a_pos");
      gl.enableVertexAttribArray(posLoc);
      gl.vertexAttribPointer(posLoc, 2, gl.FLOAT, false, 0, 0);
      const tLoc = gl.getUniformLocation(prog, "u_t");
      const resLoc = gl.getUniformLocation(prog, "u_res");

      const started = performance.now();
      let frames = 0;
      let nonBlank = false;
      const pixel = new Uint8Array(4);

      await new Promise<void>((resolve) => {
        const tick = (now: number) => {
          if (aborted || contextLost || now - started >= 2800) {
            resolve();
            return;
          }
          gl.viewport(0, 0, canvas.width, canvas.height);
          gl.uniform1f(tLoc, (now - started) / 1000);
          gl.uniform2f(resLoc, canvas.width, canvas.height);
          gl.drawArrays(gl.TRIANGLES, 0, 6);

          if (frames === 5 || frames === 30) {
            gl.readPixels(
              Math.floor(canvas.width / 2),
              Math.floor(canvas.height / 2),
              1,
              1,
              gl.RGBA,
              gl.UNSIGNED_BYTE,
              pixel,
            );
            if (pixel[0] + pixel[1] + pixel[2] > 15) nonBlank = true;
          }
          if (gl.getError() !== gl.NO_ERROR) glErrors += 1;

          frames += 1;
          const elapsedSec = Math.max(0.05, (now - started) / 1000);
          liveFps = Math.round(frames / elapsedSec);
          rafId = requestAnimationFrame(tick);
        };
        rafId = requestAnimationFrame(tick);
      });

      const elapsedSec = Math.max(0.1, (performance.now() - started) / 1000);
      const avgFps = Number((frames / elapsedSec).toFixed(1));
      const sw = isSoftwareRenderer(renderer);
      const passed = !contextLost && glErrors === 0 && nonBlank && !sw && avgFps >= 15;

      const res: GpuSanityResult = {
        renderer,
        avg_fps: avgFps,
        software_fallback: sw,
        context_lost: contextLost,
        gl_errors: glErrors + (nonBlank ? 0 : 1),
        passed,
      };
      latest = res;
      onSaveResult(res);
      onNotify(
        passed
          ? `GPU 3D check passed (${avgFps} FPS)`
          : sw
            ? "GPU check ran on software renderer"
            : "GPU 3D render check flagged an issue",
        passed,
      );

      canvas.removeEventListener("webglcontextlost", onLost);
      gl.deleteBuffer(buf);
      gl.deleteProgram(prog);
      gl.deleteShader(vs);
      gl.deleteShader(fs);
      running = false;
      return res;
    } else {
      canvas.removeEventListener("webglcontextlost", onLost);
      const res: GpuSanityResult = {
        renderer,
        avg_fps: 0,
        software_fallback: isSoftwareRenderer(renderer),
        context_lost: contextLost,
        gl_errors: 1,
        passed: false,
      };
      latest = res;
      onSaveResult(res);
      running = false;
      return res;
    }
  }

  onDestroy(() => {
    aborted = true;
    if (rafId) cancelAnimationFrame(rafId);
  });
</script>

<section class="surface-lit flex flex-col justify-between gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <Monitor size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        GPU 3D render sanity check
      </h2>
      {#if displayResult && !running}
        <span
          class="mono-telemetry rounded border px-2 py-0.5 text-[11px]"
          style={displayResult.passed
            ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
            : displayResult.software_fallback
              ? "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"
              : "border-color: var(--status-red-border); background: var(--status-red-tint); color: var(--status-red);"}
        >
          {displayResult.passed
            ? "Hardware OK"
            : displayResult.software_fallback
              ? "Software fallback"
              : "Render fault"}
        </span>
      {/if}
    </div>

    <button
      type="button"
      disabled={running}
      onclick={() => void runGpuCheck()}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:opacity-50"
    >
      <Play size={12} strokeWidth={1.75} />
      <span>{running ? `Rendering (${liveFps ?? 0} FPS)` : "Run 3s GPU test"}</span>
    </button>
  </div>

  <p class="text-[13px] text-[var(--text-secondary)]">
    Exercises a hardware WebGL2 shader pipeline for 3 seconds to detect driver crashes, context loss, or silent software rendering fallback.
  </p>

  <div class="flex items-center gap-4 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3">
    <canvas
      bind:this={canvasEl}
      width="160"
      height="90"
      class="h-[54px] w-[96px] shrink-0 rounded border border-[var(--border-hairline)] bg-[#09090b]"
    ></canvas>

    <div class="flex min-w-0 flex-1 flex-col gap-1">
      <span class="truncate text-[13px] font-medium text-[var(--text-primary)]">
        {displayResult ? displayResult.renderer : "Ready to probe WebGL2 hardware renderer"}
      </span>
      <div class="mono-telemetry flex flex-wrap gap-3 text-[12px] text-[var(--text-secondary)]">
        <span>FPS {running ? (liveFps ?? "—") : (displayResult ? displayResult.avg_fps.toFixed(0) : "—")}</span>
        <span>GL errors {displayResult ? displayResult.gl_errors : "—"}</span>
        <span>Context {displayResult ? (displayResult.context_lost ? "Lost" : "Stable") : "—"}</span>
      </div>
    </div>
  </div>
</section>
