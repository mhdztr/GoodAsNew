<script lang="ts">
  import { onDestroy } from "svelte";
  import { AlertTriangle, Camera, CameraOff, CheckCircle2 } from "lucide-svelte";
  import {
    getCameraFrame,
    preferNativeMedia,
    probeCameras,
    startCameraStream,
    stopCameraStream,
  } from "../api";

  interface Props {
    status: boolean | null;
    onSetStatus: (val: boolean | null) => void;
    onNotify?: (msg: string, chime?: boolean) => void;
  }

  let { status, onSetStatus, onNotify }: Props = $props();

  let camActive = $state(false);
  let camBackend = $state<"webview" | "v4l2">("webview");
  let camRes = $state<string | null>(null);
  let camError = $state<string | null>(null);
  let camLiveness = $state<string | null>(null);
  let camLivenessOk = $state<boolean | null>(null);
  let nativeFrameUrl = $state<string | null>(null);

  let videoEl = $state<HTMLVideoElement | null>(null);
  let imgEl = $state<HTMLImageElement | null>(null);
  let stream: MediaStream | null = null;
  let nativePollTimer: ReturnType<typeof setInterval> | null = null;
  let livenessTimer: ReturnType<typeof setTimeout> | null = null;

  let pointerCoords = $state("Move pointer over pad");
  let moved = $state(false);
  let leftClicks = $state(0);
  let rightClicks = $state(0);
  let scrollAccum = $state(0);

  const trackpadDone = $derived(
    moved && leftClicks > 0 && rightClicks > 0 && Math.abs(scrollAccum) > 0,
  );

  function analyzeFrameLuminance(source: HTMLVideoElement | HTMLImageElement): {
    mean: number;
    variance: number;
  } | null {
    const canvas = document.createElement("canvas");
    canvas.width = 64;
    canvas.height = 36;
    const ctx = canvas.getContext("2d", { willReadFrequently: true });
    if (!ctx) return null;
    try {
      ctx.drawImage(source, 0, 0, 64, 36);
      const { data } = ctx.getImageData(0, 0, 64, 36);
      const count = 64 * 36;
      let sum = 0;
      let sumSq = 0;
      for (let i = 0; i < data.length; i += 4) {
        const lum = 0.299 * data[i] + 0.587 * data[i + 1] + 0.114 * data[i + 2];
        sum += lum;
        sumSq += lum * lum;
      }
      const mean = sum / count;
      const variance = Math.max(0, sumSq / count - mean * mean);
      return { mean, variance };
    } catch {
      return null;
    }
  }

  function evaluateCapturedSource(source: HTMLVideoElement | HTMLImageElement, autoMark: boolean) {
    const stats = analyzeFrameLuminance(source);
    if (!stats) return;
    if (stats.mean < 6 && stats.variance < 10) {
      camLiveness = "Dark / blocked frame — check privacy shutter";
      camLivenessOk = false;
      if (autoMark) onSetStatus(false);
    } else if (stats.variance < 4) {
      camLiveness = "Flat solid frame — check camera ribbon";
      camLivenessOk = false;
      if (autoMark) onSetStatus(false);
    } else {
      camLiveness = "Live non-black frame verified";
      camLivenessOk = true;
      if (autoMark && status === null) {
        onSetStatus(true);
      }
    }
  }

  async function acquireWebVideoStream(): Promise<MediaStream> {
    if (!navigator.mediaDevices || typeof navigator.mediaDevices.getUserMedia !== "function") {
      throw new Error("WebView MediaDevices unavailable");
    }

    const attempts: MediaStreamConstraints[] = [
      { video: { width: { ideal: 640 }, height: { ideal: 480 } } },
      { video: true },
    ];

    try {
      const devices = await navigator.mediaDevices.enumerateDevices();
      const firstCam = devices.find((d) => d.kind === "videoinput" && d.deviceId);
      if (firstCam) {
        attempts.push({ video: { deviceId: { exact: firstCam.deviceId } } });
      }
    } catch {
      // Fall through to native V4L2 capture if needed.
    }

    let lastErr: unknown = new Error("Webcam unavailable");
    for (const constraints of attempts) {
      try {
        return await navigator.mediaDevices.getUserMedia(constraints);
      } catch (err) {
        lastErr = err;
      }
    }
    throw lastErr;
  }

  async function startNativeV4l2(autoMark: boolean): Promise<boolean> {
    await startCameraStream();
    camBackend = "v4l2";
    camActive = true;
    let analyzed = false;
    let lastSeq = 0;

    nativePollTimer = setInterval(async () => {
      try {
        const frame = await getCameraFrame();
        if (frame.error) {
          camError = frame.error;
          stopCamera();
          return;
        }
        if (frame.width > 0 && frame.height > 0) {
          camRes = `${frame.width}x${frame.height} ${frame.format}`;
        }
        if (frame.data_url && frame.frame_seq !== lastSeq) {
          lastSeq = frame.frame_seq;
          nativeFrameUrl = frame.data_url;
          if (!analyzed && frame.frame_seq >= 2) {
            analyzed = true;
            const probeImg = new Image();
            probeImg.onload = () => {
              if (camActive) {
                evaluateCapturedSource(probeImg, autoMark);
              }
            };
            probeImg.src = frame.data_url;
          }
        }
        if (!frame.running && camActive) {
          stopCamera();
        }
      } catch {
        // Keep polling while active
      }
    }, 120);
    return true;
  }

  async function startCamera(autoMark = true): Promise<boolean> {
    camError = null;
    camLiveness = null;
    camLivenessOk = null;

    // On Linux Tauri desktop, bypass WebKitGTK getUserMedia entirely (prevents WebKitWebProcess SIGABRT
    // in GStreamerCaptureDeviceManager and AppImage 'Invalid constraint' errors).
    if (await preferNativeMedia()) {
      try {
        return await startNativeV4l2(autoMark);
      } catch (nativeErr) {
        const cams = await probeCameras().catch(() => []);
        const natMsg = nativeErr instanceof Error ? nativeErr.message : String(nativeErr);
        camError =
          cams.length === 0
            ? "No camera hardware detected under /dev/video*"
            : `Native V4L2 camera stream failed (${natMsg})`;
        stopCamera();
        return false;
      }
    }

    // Windows / macOS / Browser: Progressive WebView getUserMedia
    try {
      stream = await acquireWebVideoStream();
      camBackend = "webview";
      camActive = true;
      queueMicrotask(() => {
        if (videoEl && stream) {
          videoEl.srcObject = stream;
          videoEl.onloadedmetadata = () => {
            if (videoEl) {
              camRes = `${videoEl.videoWidth}x${videoEl.videoHeight}`;
              livenessTimer = setTimeout(() => {
                if (videoEl && camActive) {
                  evaluateCapturedSource(videoEl, autoMark);
                }
              }, 450);
            }
          };
        }
      });
      return true;
    } catch (webErr) {
      try {
        return await startNativeV4l2(autoMark);
      } catch (nativeErr) {
        const cams = await probeCameras().catch(() => []);
        const webMsg = webErr instanceof Error ? webErr.message : String(webErr);
        const natMsg = nativeErr instanceof Error ? nativeErr.message : String(nativeErr);
        camError =
          cams.length === 0
            ? `No camera hardware detected (${webMsg})`
            : `Camera stream failed (${webMsg}; native V4L2: ${natMsg})`;
        stopCamera();
        return false;
      }
    }
  }

  export async function runQuickLivenessCheck(): Promise<boolean> {
    if (camActive) {
      return camLivenessOk === true;
    }
    const ok = await startCamera(true);
    if (!ok) {
      onSetStatus(false);
      return false;
    }
    const deadline = performance.now() + 2600;
    while (performance.now() < deadline && camLivenessOk === null) {
      await new Promise((r) => setTimeout(r, 120));
    }
    const verified = camLivenessOk === true;
    stopCamera();
    if (verified) {
      onNotify?.("Webcam liveness verified", true);
    }
    return verified;
  }

  async function toggleCamera() {
    if (camActive) {
      stopCamera();
      return;
    }
    await startCamera(true);
  }

  function stopCamera() {
    camActive = false;
    camRes = null;
    if (livenessTimer) {
      clearTimeout(livenessTimer);
      livenessTimer = null;
    }
    if (nativePollTimer) {
      clearInterval(nativePollTimer);
      nativePollTimer = null;
    }
    stream?.getTracks().forEach((t) => t.stop());
    stream = null;
    if (videoEl) {
      videoEl.srcObject = null;
    }
    if (camBackend === "v4l2") {
      void stopCameraStream().catch(() => {});
    }
    nativeFrameUrl = null;
  }

  function handlePadMove(e: PointerEvent) {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const x = Math.round(e.clientX - rect.left);
    const y = Math.round(e.clientY - rect.top);
    pointerCoords = `${x}, ${y} px`;
    moved = true;
  }

  function handlePadMouseDown(e: MouseEvent) {
    if (e.button === 0) leftClicks += 1;
    else if (e.button === 2) rightClicks += 1;
  }

  function handlePadWheel(e: WheelEvent) {
    e.preventDefault();
    scrollAccum += Math.round(e.deltaY);
  }

  onDestroy(() => {
    stopCamera();
  });
</script>

<section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Webcam &amp; trackpad check
      </h2>
      {#if camActive}
        <span class="mono-telemetry rounded border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2 py-0.5 text-[11px] text-[var(--text-muted)]">
          {camBackend === "v4l2" ? "Native V4L2" : "WebView"}
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-2">
      <button
        type="button"
        onclick={() => onSetStatus(status === true ? null : true)}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-1 rounded-lg border px-3 text-[12px] font-medium {status ===
        true
          ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
          : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
      >
        <CheckCircle2 size={16} strokeWidth={1.5} />
        <span>Pass</span>
      </button>
      <button
        type="button"
        onclick={() => onSetStatus(status === false ? null : false)}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-1 rounded-lg border px-3 text-[12px] font-medium {status ===
        false
          ? 'border-[var(--status-red-border)] bg-[var(--status-red-tint)] text-[var(--status-red)]'
          : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
      >
        <AlertTriangle size={16} strokeWidth={1.5} />
        <span>Issue</span>
      </button>
    </div>
  </div>

  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <!-- Webcam -->
    <div
      class="flex flex-col justify-between gap-3 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-4"
    >
      <div class="flex items-center justify-between gap-2">
        <button
          type="button"
          onclick={toggleCamera}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3 text-[12px] font-medium text-[var(--text-primary)]"
        >
          {#if camActive}
            <CameraOff size={16} strokeWidth={1.5} />
            <span>Stop camera</span>
          {:else}
            <Camera size={16} strokeWidth={1.5} />
            <span>Preview webcam</span>
          {/if}
        </button>

        {#if camRes}
          <span class="mono-telemetry text-[11px] text-[var(--text-secondary)]">{camRes}</span>
        {/if}
      </div>

      {#if camActive && camBackend === "webview"}
        <video
          bind:this={videoEl}
          autoplay
          muted
          playsinline
          class="aspect-video w-full rounded border border-[var(--border-hairline)] bg-black object-cover"
        ></video>
      {:else if camActive && camBackend === "v4l2"}
        {#if nativeFrameUrl}
          <img
            bind:this={imgEl}
            src={nativeFrameUrl}
            alt="Live webcam preview"
            class="aspect-video w-full rounded border border-[var(--border-hairline)] bg-black object-cover"
          />
        {:else}
          <div
            class="flex aspect-video w-full items-center justify-center rounded border border-dashed border-[var(--border-hairline)] px-3 text-center text-[12px] text-[var(--text-muted)]"
          >
            Opening V4L2 camera stream
          </div>
        {/if}
      {:else}
        <div
          class="flex aspect-video w-full items-center justify-center rounded border border-dashed border-[var(--border-hairline)] px-3 text-center text-[12px] text-[var(--text-muted)]"
        >
          {camError ?? "Camera preview stopped"}
        </div>
      {/if}

      {#if camLiveness}
        <p
          class="mono-telemetry text-[11px]"
          style="color: {camLivenessOk ? 'var(--status-green)' : 'var(--status-yellow)'};"
        >
          {camLiveness}
        </p>
      {/if}
    </div>

    <!-- Trackpad -->
    <div
      class="flex flex-col justify-between gap-3 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-4"
    >
      <div class="flex items-center justify-between text-[12px] text-[var(--text-secondary)]">
        <span>
          Trackpad surface
          {#if trackpadDone}
            <span class="ml-1.5 text-[11px]" style="color: var(--status-green);">Verified</span>
          {/if}
        </span>
        <button
          type="button"
          onclick={() => {
            moved = false;
            leftClicks = 0;
            rightClicks = 0;
            scrollAccum = 0;
            pointerCoords = "Move pointer over pad";
          }}
          class="cursor-pointer text-[12px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
        >
          Reset
        </button>
      </div>

      <button
        type="button"
        aria-label="Trackpad click and scroll test pad"
        onclick={(e) => e.preventDefault()}
        onpointermove={handlePadMove}
        onmousedown={handlePadMouseDown}
        oncontextmenu={(e) => e.preventDefault()}
        onwheel={handlePadWheel}
        class="flex aspect-video w-full cursor-crosshair flex-col items-center justify-center gap-1 rounded border border-dashed border-[var(--border-strong)] bg-[var(--bg-surface)] p-3 text-center select-none"
      >
        <span class="mono-telemetry text-[13px] text-[var(--text-primary)]">{pointerCoords}</span>
        <span class="text-[12px] text-[var(--text-muted)]">
          Move, left-click, right-click, and scroll inside
        </span>
      </button>

      <div class="mono-telemetry flex flex-wrap justify-between gap-1 text-[11px]">
        <span style="color: {moved ? 'var(--status-green)' : 'var(--text-muted)'};">
          Move {moved ? "ok" : "—"}
        </span>
        <span style="color: {leftClicks > 0 ? 'var(--status-green)' : 'var(--text-muted)'};">
          L {leftClicks}
        </span>
        <span style="color: {rightClicks > 0 ? 'var(--status-green)' : 'var(--text-muted)'};">
          R {rightClicks}
        </span>
        <span
          style="color: {Math.abs(scrollAccum) > 0 ? 'var(--status-green)' : 'var(--text-muted)'};"
        >
          Scroll {scrollAccum}
        </span>
      </div>
    </div>
  </div>
</section>
