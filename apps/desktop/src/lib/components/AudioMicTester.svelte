<script lang="ts">
  import { onDestroy } from "svelte";
  import { AlertTriangle, CheckCircle2, Mic, MicOff, Play, Square } from "lucide-svelte";
  import {
    getMicMeterStatus,
    preferNativeMedia,
    probeAudioDevices,
    setMicTargetFreq,
    startMicMeter,
    stopMicMeter,
  } from "../api";
  import type { AudioLoopbackResult } from "../types";

  interface Props {
    status: boolean | null;
    savedLoopback?: AudioLoopbackResult | null;
    onSetStatus: (val: boolean | null) => void;
    onSaveLoopback?: (res: AudioLoopbackResult) => void;
    onNotify?: (msg: string, chime?: boolean) => void;
  }

  let { status, savedLoopback = null, onSetStatus, onSaveLoopback, onNotify }: Props = $props();

  let activeTone = $state<"left" | "right" | "rattle" | null>(null);
  let micRunning = $state(false);
  let micBackend = $state<string>("webaudio");
  let micLevel = $state(0);
  let micPeak = $state(0);
  let micError = $state<string | null>(null);
  let loopbackRunning = $state(false);
  let loopbackStage = $state<string>("");
  let loopbackResult = $state<AudioLoopbackResult | null>(null);

  let toneCtx: AudioContext | null = null;
  let micCtx: AudioContext | null = null;
  let micAnalyser: AnalyserNode | null = null;
  let micStream: MediaStream | null = null;
  let rafId: number | null = null;
  let nativePollTimer: ReturnType<typeof setInterval> | null = null;
  let nativeToneRatio = 0;
  let loopbackAborted = false;

  const shownLoopback = $derived(loopbackResult ?? savedLoopback);

  function computeGoertzelRatio(samples: Float32Array, sampleRate: number, targetHz: number): number {
    const n = samples.length;
    if (n < 32 || targetHz <= 0 || sampleRate <= 0) return 0;
    const k = Math.floor(0.5 + (n * targetHz) / sampleRate);
    const omega = (2 * Math.PI * k) / n;
    const coeff = 2 * Math.cos(omega);
    let q1 = 0;
    let q2 = 0;
    let totalEnergy = 0;
    for (let i = 0; i < n; i++) {
      const x = samples[i];
      totalEnergy += x * x;
      const q0 = coeff * q1 - q2 + x;
      q2 = q1;
      q1 = q0;
    }
    if (totalEnergy < 1e-7) return 0;
    const power = Math.max(0, q1 * q1 + q2 * q2 - q1 * q2 * coeff);
    const toneRms = Math.sqrt(power) / n;
    const totalRms = Math.sqrt(totalEnergy / n);
    return totalRms < 1e-5 ? 0 : Math.min(4, toneRms / totalRms);
  }

  function playTone(channel: "left" | "right" | "rattle", durationSec = 0.85, freqOverride?: number) {
    try {
      toneCtx?.close();
      toneCtx = new AudioContext();
      const osc = toneCtx.createOscillator();
      const gain = toneCtx.createGain();
      const panner = toneCtx.createStereoPanner();

      if (channel === "left") {
        osc.type = "sine";
        osc.frequency.value = freqOverride ?? 440;
        panner.pan.value = -1;
      } else if (channel === "right") {
        osc.type = "sine";
        osc.frequency.value = freqOverride ?? 523.25;
        panner.pan.value = 1;
      } else {
        osc.type = "triangle";
        osc.frequency.value = freqOverride ?? 160;
        panner.pan.value = 0;
      }

      const now = toneCtx.currentTime;
      gain.gain.setValueAtTime(0.001, now);
      gain.gain.exponentialRampToValueAtTime(0.22, now + 0.04);
      gain.gain.exponentialRampToValueAtTime(0.001, now + durationSec);

      osc.connect(panner).connect(gain).connect(toneCtx.destination);
      activeTone = channel;
      osc.start(now);
      osc.stop(now + durationSec + 0.04);
      osc.onended = () => {
        if (activeTone === channel) activeTone = null;
      };
    } catch {
      activeTone = null;
    }
  }

  async function acquireWebAudioStream(): Promise<MediaStream> {
    if (!navigator.mediaDevices || typeof navigator.mediaDevices.getUserMedia !== "function") {
      throw new Error("WebView MediaDevices unavailable");
    }

    const attempts: MediaStreamConstraints[] = [
      { audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false } },
      { audio: true },
    ];

    try {
      const devices = await navigator.mediaDevices.enumerateDevices();
      const firstInput = devices.find((d) => d.kind === "audioinput" && d.deviceId);
      if (firstInput) {
        attempts.push({ audio: { deviceId: { exact: firstInput.deviceId } } });
      }
    } catch {
      // Ignore enumerateDevices errors and fall through to native capture if needed.
    }

    let lastErr: unknown = new Error("Microphone unavailable");
    for (const constraints of attempts) {
      try {
        return await navigator.mediaDevices.getUserMedia(constraints);
      } catch (err) {
        lastErr = err;
      }
    }
    throw lastErr;
  }

  async function startNativeMic(targetFreqHz: number | null): Promise<string> {
    const backend = await startMicMeter(targetFreqHz);
    micBackend = backend;
    micRunning = true;
    nativeToneRatio = 0;
    nativePollTimer = setInterval(async () => {
      try {
        const st = await getMicMeterStatus();
        micLevel = st.level_pct;
        if (st.peak_pct > micPeak) micPeak = st.peak_pct;
        nativeToneRatio = st.tone_ratio;
        if (!st.running && micRunning) {
          stopMic();
        }
      } catch {
        // Keep polling until stopped
      }
    }, 70);
    return backend;
  }

  async function startMicCapture(targetFreqHz: number | null = null): Promise<string> {
    micError = null;
    micPeak = 0;

    // On Linux Tauri desktop, bypass WebKitGTK getUserMedia entirely (prevents WebKitWebProcess SIGABRT
    // in GStreamerCaptureDeviceManager and AppImage 'Invalid constraint' errors).
    if (await preferNativeMedia()) {
      try {
        return await startNativeMic(targetFreqHz);
      } catch (nativeErr) {
        const hw = await probeAudioDevices().catch(() => ({ cards: [], native_backend: null }));
        const natMsg = nativeErr instanceof Error ? nativeErr.message : String(nativeErr);
        micError =
          hw.cards.length === 0
            ? `No audio input hardware detected (${natMsg})`
            : `Native mic capture unavailable (${natMsg})`;
        stopMic();
        throw new Error(micError);
      }
    }

    // Windows / macOS / Browser: Progressive WebView getUserMedia constraints
    try {
      const stream = await acquireWebAudioStream();
      micStream = stream;
      micCtx = new AudioContext();
      const source = micCtx.createMediaStreamSource(stream);
      const analyser = micCtx.createAnalyser();
      analyser.fftSize = 512;
      source.connect(analyser);
      micAnalyser = analyser;

      const data = new Uint8Array(analyser.frequencyBinCount);
      micBackend = "webaudio";
      micRunning = true;

      const tick = () => {
        if (!micRunning || !micAnalyser) return;
        micAnalyser.getByteTimeDomainData(data);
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
      return "webaudio";
    } catch (webErr) {
      try {
        return await startNativeMic(targetFreqHz);
      } catch (nativeErr) {
        const hw = await probeAudioDevices().catch(() => ({ cards: [], native_backend: null }));
        const webMsg = webErr instanceof Error ? webErr.message : String(webErr);
        const natMsg = nativeErr instanceof Error ? nativeErr.message : String(nativeErr);
        micError =
          hw.cards.length === 0
            ? `No audio input hardware detected (${webMsg})`
            : `Mic capture unavailable (${webMsg}; native fallback: ${natMsg})`;
        stopMic();
        throw new Error(micError);
      }
    }
  }

  async function toggleMic() {
    if (micRunning) {
      stopMic();
      return;
    }
    try {
      await startMicCapture(null);
    } catch {
      // Error surfaced in micError
    }
  }

  function stopMic() {
    micRunning = false;
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    if (nativePollTimer !== null) {
      clearInterval(nativePollTimer);
      nativePollTimer = null;
    }
    micStream?.getTracks().forEach((t) => t.stop());
    micStream = null;
    micAnalyser = null;
    void micCtx?.close().catch(() => {});
    micCtx = null;
    if (micBackend !== "webaudio") {
      void stopMicMeter().catch(() => {});
    }
    micLevel = 0;
  }

  function sampleWebToneRatio(freqHz: number): number {
    if (!micAnalyser || !micCtx) return 0;
    const buf = new Float32Array(micAnalyser.fftSize);
    micAnalyser.getFloatTimeDomainData(buf);
    return computeGoertzelRatio(buf, micCtx.sampleRate, freqHz);
  }

  async function measureStage(freqHz: number | null, ms: number): Promise<{ peakLvl: number; peakRatio: number }> {
    if (micBackend !== "webaudio") {
      await setMicTargetFreq(freqHz).catch(() => {});
    }
    const start = performance.now();
    let peakLvl = 0;
    let peakRatio = 0;
    while (!loopbackAborted && performance.now() - start < ms) {
      if (micLevel > peakLvl) peakLvl = micLevel;
      if (freqHz !== null) {
        const r = micBackend === "webaudio" ? sampleWebToneRatio(freqHz) : nativeToneRatio;
        if (r > peakRatio) peakRatio = r;
      }
      await new Promise((r) => setTimeout(r, 60));
    }
    return { peakLvl, peakRatio };
  }

  export async function runAutomatedLoopback(): Promise<AudioLoopbackResult | null> {
    if (loopbackRunning) return null;
    loopbackAborted = false;
    loopbackRunning = true;
    micError = null;
    const wasRunning = micRunning;

    try {
      const backend = micRunning ? micBackend : await startMicCapture(null);

      loopbackStage = "Measuring room noise floor";
      const ambient = await measureStage(null, 600);
      if (loopbackAborted) return null;

      loopbackStage = "Testing left speaker (880 Hz)";
      playTone("left", 0.78, 880);
      const left = await measureStage(880, 820);
      if (loopbackAborted) return null;

      loopbackStage = "Testing right speaker (1320 Hz)";
      playTone("right", 0.78, 1320);
      const right = await measureStage(1320, 820);
      if (loopbackAborted) return null;

      loopbackStage = "Testing bass response (160 Hz)";
      playTone("rattle", 0.78, 160);
      const bass = await measureStage(160, 820);
      if (loopbackAborted) return null;

      const thresholdLvl = Math.max(ambient.peakLvl + 4, 5);
      const leftOk = left.peakRatio >= 0.16 || left.peakLvl >= thresholdLvl;
      const rightOk = right.peakRatio >= 0.16 || right.peakLvl >= thresholdLvl;
      const bassOk = bass.peakRatio >= 0.14 || bass.peakLvl >= thresholdLvl;
      const peakPct = Math.max(left.peakLvl, right.peakLvl, bass.peakLvl, micPeak);
      const passed = (leftOk && rightOk) || (peakPct >= thresholdLvl && (leftOk || rightOk));

      const res: AudioLoopbackResult = {
        backend,
        noise_floor_pct: ambient.peakLvl,
        left_detected: leftOk,
        right_detected: rightOk,
        bass_detected: bassOk,
        peak_mic_pct: peakPct,
        passed,
      };
      loopbackResult = res;
      onSaveLoopback?.(res);
      onSetStatus(passed);
      onNotify?.(
        passed
          ? `Audio loopback passed (${backend})`
          : "Audio loopback did not hear speaker tones — check volume or mute switch",
        passed,
      );
      return res;
    } catch {
      return null;
    } finally {
      loopbackRunning = false;
      loopbackStage = "";
      if (!wasRunning) {
        stopMic();
      }
    }
  }

  function cancelLoopback() {
    loopbackAborted = true;
    loopbackRunning = false;
    loopbackStage = "";
    stopMic();
  }

  onDestroy(() => {
    loopbackAborted = true;
    stopMic();
    void toneCtx?.close().catch(() => {});
  });
</script>

<section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Audio &amp; microphone check
      </h2>
      {#if micRunning || shownLoopback}
        <span class="mono-telemetry rounded border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2 py-0.5 text-[11px] text-[var(--text-muted)]">
          {micRunning ? micBackend : shownLoopback?.backend}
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

  <div class="flex flex-wrap items-center gap-2">
    {#if loopbackRunning}
      <button
        type="button"
        onclick={cancelLoopback}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-3 text-[12px] font-medium text-[var(--status-red)]"
      >
        <Square size={12} strokeWidth={1.75} />
        <span>Stop auto test</span>
      </button>
    {:else}
      <button
        type="button"
        onclick={() => void runAutomatedLoopback()}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
      >
        <Play size={12} strokeWidth={1.75} />
        <span>Auto loopback (3.5s)</span>
      </button>
    {/if}

    <button
      type="button"
      onclick={() => playTone("left")}
      disabled={loopbackRunning}
      class="pressable inline-flex h-8 cursor-pointer items-center rounded-lg border px-3 text-[12px] font-medium disabled:opacity-50 {activeTone ===
      'left'
        ? 'border-[var(--border-strong)] bg-[var(--bg-raised)] text-[var(--text-primary)]'
        : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      Left 440 Hz
    </button>
    <button
      type="button"
      onclick={() => playTone("right")}
      disabled={loopbackRunning}
      class="pressable inline-flex h-8 cursor-pointer items-center rounded-lg border px-3 text-[12px] font-medium disabled:opacity-50 {activeTone ===
      'right'
        ? 'border-[var(--border-strong)] bg-[var(--bg-raised)] text-[var(--text-primary)]'
        : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      Right 523 Hz
    </button>
    <button
      type="button"
      onclick={() => playTone("rattle")}
      disabled={loopbackRunning}
      class="pressable inline-flex h-8 cursor-pointer items-center rounded-lg border px-3 text-[12px] font-medium disabled:opacity-50 {activeTone ===
      'rattle'
        ? 'border-[var(--border-strong)] bg-[var(--bg-raised)] text-[var(--text-primary)]'
        : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      Bass 160 Hz
    </button>
  </div>

  <div
    class="flex flex-col gap-3 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-4"
  >
    <div class="flex items-center justify-between gap-2">
      <button
        type="button"
        onclick={toggleMic}
        disabled={loopbackRunning}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3 text-[12px] font-medium text-[var(--text-primary)] disabled:opacity-50"
      >
        {#if micRunning}
          <MicOff size={16} strokeWidth={1.5} />
          <span>Stop mic meter</span>
        {:else}
          <Mic size={16} strokeWidth={1.5} />
          <span>Test microphone</span>
        {/if}
      </button>

      <span class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
        {#if loopbackStage}
          {loopbackStage}
        {:else}
          Level {micLevel}% · Peak {micPeak}%
        {/if}
      </span>
    </div>

    <div class="h-2 w-full overflow-hidden rounded bg-[var(--bg-raised)]">
      <div
        class="h-full w-full origin-left rounded"
        style="transform: scaleX({Math.max(0.01, micLevel / 100)}); background: var(--status-green);"
      ></div>
    </div>

    {#if shownLoopback && !loopbackRunning}
      <div class="mono-telemetry flex flex-wrap items-center justify-between gap-2 text-[11px] text-[var(--text-secondary)]">
        <span style="color: {shownLoopback.passed ? 'var(--status-green)' : 'var(--status-yellow)'};">
          {shownLoopback.passed ? "Loopback verified" : "Tone pickup weak — check speaker volume"}
        </span>
        <span>
          L {shownLoopback.left_detected ? "ok" : "miss"} · R {shownLoopback.right_detected ? "ok" : "miss"} · Bass {shownLoopback.bass_detected ? "ok" : "miss"} · Peak {shownLoopback.peak_mic_pct}%
        </span>
      </div>
    {/if}

    {#if micError}
      <p class="text-[12px]" style="color: var(--status-yellow);">{micError}</p>
    {/if}
  </div>
</section>
