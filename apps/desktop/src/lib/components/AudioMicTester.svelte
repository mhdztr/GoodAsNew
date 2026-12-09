<script lang="ts">
  import { onDestroy } from "svelte";
  import { AlertTriangle, CheckCircle2, Mic, MicOff, Volume2 } from "lucide-svelte";

  interface Props {
    status: boolean | null;
    onSetStatus: (val: boolean | null) => void;
  }

  let { status, onSetStatus }: Props = $props();

  let activeTone = $state<"left" | "right" | "rattle" | null>(null);
  let micRunning = $state(false);
  let micLevel = $state(0);
  let micPeak = $state(0);
  let micError = $state<string | null>(null);

  let toneCtx: AudioContext | null = null;
  let micCtx: AudioContext | null = null;
  let micStream: MediaStream | null = null;
  let rafId: number | null = null;

  function playTone(channel: "left" | "right" | "rattle") {
    try {
      toneCtx?.close();
      toneCtx = new AudioContext();
      const osc = toneCtx.createOscillator();
      const gain = toneCtx.createGain();
      const panner = toneCtx.createStereoPanner();

      if (channel === "left") {
        osc.type = "sine";
        osc.frequency.value = 440;
        panner.pan.value = -1;
      } else if (channel === "right") {
        osc.type = "sine";
        osc.frequency.value = 523.25;
        panner.pan.value = 1;
      } else {
        osc.type = "triangle";
        osc.frequency.value = 160;
        panner.pan.value = 0;
      }

      const now = toneCtx.currentTime;
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.exponentialRampToValueAtTime(0.18, now + 0.04);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.85);

      osc.connect(panner).connect(gain).connect(toneCtx.destination);
      activeTone = channel;
      osc.start(now);
      osc.stop(now + 0.9);
      osc.onended = () => {
        if (activeTone === channel) activeTone = null;
      };
    } catch {
      activeTone = null;
    }
  }

  async function toggleMic() {
    if (micRunning) {
      stopMic();
      return;
    }
    micError = null;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      micStream = stream;
      micCtx = new AudioContext();
      const source = micCtx.createMediaStreamSource(stream);
      const analyser = micCtx.createAnalyser();
      analyser.fftSize = 256;
      source.connect(analyser);

      const data = new Uint8Array(analyser.frequencyBinCount);
      micRunning = true;
      micPeak = 0;

      const tick = () => {
        if (!micRunning) return;
        analyser.getByteTimeDomainData(data);
        let maxDev = 0;
        for (const v of data) {
          const dev = Math.abs(v - 128) / 128;
          if (dev > maxDev) maxDev = dev;
        }
        const pct = Math.min(100, Math.round(maxDev * 160));
        micLevel = pct;
        if (pct > micPeak) micPeak = pct;
        rafId = requestAnimationFrame(tick);
      };
      rafId = requestAnimationFrame(tick);
    } catch (err) {
      micError = err instanceof Error ? err.message : "Microphone permission denied or unavailable";
      stopMic();
    }
  }

  function stopMic() {
    micRunning = false;
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    micStream?.getTracks().forEach((t) => t.stop());
    micStream = null;
    void micCtx?.close().catch(() => {});
    micCtx = null;
    micLevel = 0;
  }

  onDestroy(() => {
    stopMic();
    void toneCtx?.close().catch(() => {});
  });
</script>

<section
  class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
>
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <Volume2 size={16} strokeWidth={1.5} class="text-[var(--text-secondary)]" />
      <h3 class="text-sm font-semibold text-[var(--text-primary)]">Audio &amp; microphone check</h3>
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

  <div class="flex flex-wrap gap-2">
    <button
      type="button"
      onclick={() => playTone("left")}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-medium {activeTone ===
      'left'
        ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text-primary)]'
        : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      Left speaker (440 Hz)
    </button>
    <button
      type="button"
      onclick={() => playTone("right")}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-medium {activeTone ===
      'right'
        ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text-primary)]'
        : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      Right speaker (523 Hz)
    </button>
    <button
      type="button"
      onclick={() => playTone("rattle")}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-medium {activeTone ===
      'rattle'
        ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text-primary)]'
        : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      Bass rattle check (160 Hz)
    </button>
  </div>

  <div
    class="flex flex-col gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3"
  >
    <div class="flex items-center justify-between gap-2">
      <button
        type="button"
        onclick={toggleMic}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-[var(--border-strong)] bg-[var(--bg-surface)] px-2.5 text-xs font-medium text-[var(--text-primary)]"
      >
        {#if micRunning}
          <MicOff size={13} strokeWidth={1.5} />
          <span>Stop mic meter</span>
        {:else}
          <Mic size={13} strokeWidth={1.5} />
          <span>Test microphone</span>
        {/if}
      </button>

      <span class="mono-telemetry text-xs text-[var(--text-secondary)]">
        Level {micLevel}% · Peak {micPeak}%
      </span>
    </div>

    <div class="h-2 w-full overflow-hidden rounded bg-[var(--bg-elevated)]">
      <div
        class="h-full rounded"
        style="width: {micLevel}%; background: var(--status-green);"
      ></div>
    </div>

    {#if micError}
      <p class="text-xs" style="color: var(--status-yellow);">{micError}</p>
    {/if}
  </div>
</section>
