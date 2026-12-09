<script lang="ts">
  import { onDestroy } from "svelte";
  import { AlertTriangle, Camera, CameraOff, CheckCircle2, MousePointer } from "lucide-svelte";

  interface Props {
    status: boolean | null;
    onSetStatus: (val: boolean | null) => void;
  }

  let { status, onSetStatus }: Props = $props();

  let camActive = $state(false);
  let camRes = $state<string | null>(null);
  let camError = $state<string | null>(null);
  let videoEl = $state<HTMLVideoElement | null>(null);
  let stream: MediaStream | null = null;

  let pointerCoords = $state("Move pointer over pad");
  let leftClicks = $state(0);
  let rightClicks = $state(0);
  let scrollAccum = $state(0);

  async function toggleCamera() {
    if (camActive) {
      stopCamera();
      return;
    }
    camError = null;
    try {
      stream = await navigator.mediaDevices.getUserMedia({ video: true });
      camActive = true;
      queueMicrotask(() => {
        if (videoEl && stream) {
          videoEl.srcObject = stream;
          videoEl.onloadedmetadata = () => {
            if (videoEl) {
              camRes = `${videoEl.videoWidth}x${videoEl.videoHeight}`;
            }
          };
        }
      });
    } catch (err) {
      camError = err instanceof Error ? err.message : "Webcam permission denied or unavailable";
      stopCamera();
    }
  }

  function stopCamera() {
    camActive = false;
    camRes = null;
    stream?.getTracks().forEach((t) => t.stop());
    stream = null;
    if (videoEl) {
      videoEl.srcObject = null;
    }
  }

  function handlePadMove(e: PointerEvent) {
    const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const x = Math.round(e.clientX - rect.left);
    const y = Math.round(e.clientY - rect.top);
    pointerCoords = `${x}, ${y} px`;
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

<section
  class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
>
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <Camera size={16} strokeWidth={1.5} class="text-[var(--text-secondary)]" />
      <h3 class="text-sm font-semibold text-[var(--text-primary)]">Webcam &amp; trackpad check</h3>
    </div>

    <div class="flex items-center gap-1.5">
      <button
        type="button"
        onclick={() => onSetStatus(status === true ? null : true)}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2 text-xs font-medium {status ===
        true
          ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
          : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
      >
        <CheckCircle2 size={13} strokeWidth={1.5} />
        <span>Pass</span>
      </button>
      <button
        type="button"
        onclick={() => onSetStatus(status === false ? null : false)}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2 text-xs font-medium {status ===
        false
          ? 'border-[var(--status-red-border)] bg-[var(--status-red-tint)] text-[var(--status-red)]'
          : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
      >
        <AlertTriangle size={13} strokeWidth={1.5} />
        <span>Issue</span>
      </button>
    </div>
  </div>

  <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
    <!-- Webcam -->
    <div
      class="flex flex-col justify-between gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3"
    >
      <div class="flex items-center justify-between gap-2">
        <button
          type="button"
          onclick={toggleCamera}
          class="pressable inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-[var(--border-strong)] bg-[var(--bg-surface)] px-2.5 text-xs font-medium text-[var(--text-primary)]"
        >
          {#if camActive}
            <CameraOff size={13} strokeWidth={1.5} />
            <span>Stop camera</span>
          {:else}
            <Camera size={13} strokeWidth={1.5} />
            <span>Preview webcam</span>
          {/if}
        </button>

        {#if camRes}
          <span class="mono-telemetry text-[11px] text-[var(--text-secondary)]">{camRes}</span>
        {/if}
      </div>

      {#if camActive}
        <video
          bind:this={videoEl}
          autoplay
          muted
          playsinline
          class="aspect-video w-full rounded-md border border-[var(--border-hairline)] bg-black object-cover"
        ></video>
      {:else}
        <div
          class="flex aspect-video w-full items-center justify-center rounded-md border border-dashed border-[var(--border-hairline)] text-xs text-[var(--text-muted)]"
        >
          {camError ?? "Camera preview stopped"}
        </div>
      {/if}
    </div>

    <!-- Trackpad -->
    <div
      class="flex flex-col justify-between gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3"
    >
      <div class="flex items-center justify-between text-xs text-[var(--text-secondary)]">
        <span class="inline-flex items-center gap-1.5">
          <MousePointer size={13} strokeWidth={1.5} />
          Trackpad surface
        </span>
        <button
          type="button"
          onclick={() => {
            leftClicks = 0;
            rightClicks = 0;
            scrollAccum = 0;
          }}
          class="cursor-pointer text-[11px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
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
        class="flex aspect-video w-full cursor-crosshair flex-col items-center justify-center gap-1 rounded-md border border-dashed border-[var(--border-strong)] bg-[var(--bg-surface)] p-2 text-center select-none"
      >
        <span class="mono-telemetry text-xs text-[var(--text-primary)]">{pointerCoords}</span>
        <span class="text-[11px] text-[var(--text-muted)]">
          Left-click, right-click, and two-finger scroll inside
        </span>
      </button>

      <div class="mono-telemetry flex justify-between text-[11px] text-[var(--text-secondary)]">
        <span>L-Click: {leftClicks}</span>
        <span>R-Click: {rightClicks}</span>
        <span>Scroll: {scrollAccum}</span>
      </div>
    </div>
  </div>
</section>
