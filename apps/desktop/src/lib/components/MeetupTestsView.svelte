<script lang="ts">
  import { AlertTriangle, CheckCircle2, Image, Play, Square } from "lucide-svelte";
  import type { PhysicalChecklist, UsbPortCheck } from "../types";
  import AudioMicTester from "./AudioMicTester.svelte";
  import DeadPixelModal from "./DeadPixelModal.svelte";
  import DisplayMotionModal from "./DisplayMotionModal.svelte";
  import GpuSanityTester from "./GpuSanityTester.svelte";
  import KeyboardTester from "./KeyboardTester.svelte";
  import PortHotplugTester from "./PortHotplugTester.svelte";
  import PowerDrainTester from "./PowerDrainTester.svelte";
  import RamSweepTester from "./RamSweepTester.svelte";
  import StorageBenchTester from "./StorageBenchTester.svelte";
  import ThermalStressTester from "./ThermalStressTester.svelte";
  import TouchscreenModal from "./TouchscreenModal.svelte";
  import WebcamTrackpadTester from "./WebcamTrackpadTester.svelte";
  import WirelessLiveTester from "./WirelessLiveTester.svelte";

  interface Props {
    checklist: PhysicalChecklist | null;
    expectedRefreshHz?: number | null;
    onSaveChecklist: (next: PhysicalChecklist) => void;
    onOpenListingCard: () => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let {
    checklist,
    expectedRefreshHz = null,
    onSaveChecklist,
    onOpenListingCard,
    onNotify,
  }: Props = $props();

  let showDeadPixelModal = $state(false);
  let showDisplayMotionModal = $state(false);
  let showTouchscreenModal = $state(false);

  // Automated Meetup Suite state
  let suiteRunning = $state(false);
  let suiteAborted = false;
  let suiteStepLabel = $state("");
  let suiteProgress = $state(0);
  let includeAudioChirp = $state(false);
  let includeThermalBurst = $state(true);
  let includeWebcamCheck = $state(true);
  let measuringHz = $state(false);

  // Child component references for automated orchestration
  let storageRef = $state<ReturnType<typeof StorageBenchTester> | null>(null);
  let gpuRef = $state<ReturnType<typeof GpuSanityTester> | null>(null);
  let ramRef = $state<ReturnType<typeof RamSweepTester> | null>(null);
  let wirelessRef = $state<ReturnType<typeof WirelessLiveTester> | null>(null);
  let thermalRef = $state<ReturnType<typeof ThermalStressTester> | null>(null);
  let audioRef = $state<ReturnType<typeof AudioMicTester> | null>(null);
  let webcamRef = $state<ReturnType<typeof WebcamTrackpadTester> | null>(null);

  function current(): PhysicalChecklist {
    return (
      checklist ?? {
        dead_pixels_passed: null,
        keyboard_passed: null,
        audio_mic_passed: null,
        webcam_passed: null,
        ports_checked: [],
        notes: null,
        usb_ports_verified: [],
      }
    );
  }

  const allChecksPassed = $derived.by(() => {
    const c = checklist;
    if (!c) return false;
    return (
      c.dead_pixels_passed === true &&
      c.keyboard_passed === true &&
      c.audio_mic_passed === true &&
      c.webcam_passed === true
    );
  });

  const refreshMismatch = $derived.by(() => {
    const measured = current().display_measured_hz;
    if (!measured || !expectedRefreshHz) return false;
    return Math.abs(measured - expectedRefreshHz) > 8;
  });

  function updateField<K extends keyof PhysicalChecklist>(key: K, val: PhysicalChecklist[K]) {
    onSaveChecklist({ ...current(), [key]: val });
    if (
      key === "dead_pixels_passed" ||
      key === "keyboard_passed" ||
      key === "audio_mic_passed" ||
      key === "webcam_passed" ||
      key === "touchscreen_passed"
    ) {
      if (val === true) onNotify("Check marked passed", true);
      else if (val === false) onNotify("Issue recorded");
    }
  }

  function togglePortItem(item: string) {
    const cur = current();
    const exists = cur.ports_checked.includes(item);
    const nextPorts = exists
      ? cur.ports_checked.filter((p) => p !== item)
      : [...cur.ports_checked, item];
    onSaveChecklist({ ...cur, ports_checked: nextPorts });
    if (!exists) onNotify(`${item} verified`);
  }

  function autoVerifyPort(item: string) {
    const cur = current();
    if (!cur.ports_checked.includes(item)) {
      onSaveChecklist({ ...cur, ports_checked: [...cur.ports_checked, item] });
    }
  }

  function recordUsbPort(port: UsbPortCheck) {
    const cur = current();
    const existing = cur.usb_ports_verified ?? [];
    const already = existing.some(
      (p) => p.label === port.label && p.speed_mbps === port.speed_mbps,
    );
    if (!already) {
      onSaveChecklist({
        ...cur,
        usb_ports_verified: [...existing, port],
      });
    }
  }

  async function measureInlineRefreshHz(): Promise<number | null> {
    measuringHz = true;
    try {
      const deltas: number[] = [];
      let lastTs = performance.now();
      const started = lastTs;
      await new Promise<void>((resolve) => {
        const step = (now: number) => {
          const dt = now - lastTs;
          lastTs = now;
          if (dt > 1 && dt < 120) deltas.push(dt);
          if (now - started >= 1100 || deltas.length >= 65) {
            resolve();
            return;
          }
          requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
      });
      if (deltas.length < 8) return null;
      const avg = deltas.reduce((a, b) => a + b, 0) / deltas.length;
      const hz = Number((1000 / avg).toFixed(1));
      updateField("display_measured_hz", hz);
      return hz;
    } finally {
      measuringHz = false;
    }
  }

  async function runAutomatedSuite() {
    if (suiteRunning) return;
    suiteRunning = true;
    suiteAborted = false;
    suiteProgress = 2;

    const totalSteps =
      5 +
      (includeWebcamCheck ? 1 : 0) +
      (includeAudioChirp ? 1 : 0) +
      (includeThermalBurst ? 1 : 0);
    let completed = 0;
    const advance = (label: string) => {
      suiteStepLabel = label;
      suiteProgress = Math.min(99, Math.round((completed / totalSteps) * 100));
    };

    try {
      advance("Measuring display refresh rate");
      await measureInlineRefreshHz();
      completed += 1;
      if (suiteAborted) return;

      advance("Running 32 MiB storage speed & stall bench");
      await storageRef?.runBench();
      completed += 1;
      if (suiteAborted) return;

      advance("Running 64 MiB 3-pass RAM integrity sweep");
      await ramRef?.runSweepAndWait(64);
      completed += 1;
      if (suiteAborted) return;

      advance("Running 3s WebGL2 GPU render sanity check");
      await gpuRef?.runGpuCheck();
      completed += 1;
      if (suiteAborted) return;

      advance("Checking offline Wi-Fi antenna & Bluetooth radios");
      await wirelessRef?.runWirelessCheck();
      completed += 1;
      if (suiteAborted) return;

      if (includeWebcamCheck) {
        advance("Verifying webcam liveness");
        await webcamRef?.runQuickLivenessCheck();
        completed += 1;
        if (suiteAborted) return;
      }

      if (includeAudioChirp) {
        advance("Running 3.5s acoustic speaker-to-mic loopback");
        await audioRef?.runAutomatedLoopback();
        completed += 1;
        if (suiteAborted) return;
      }

      if (includeThermalBurst) {
        advance("Running 15s thermal & fan stress check");
        await thermalRef?.runBurstAndWait(15);
        completed += 1;
        if (suiteAborted) return;
      }

      suiteProgress = 100;
      suiteStepLabel = "Automated suite completed";
      onNotify("Automated meetup checks finished and saved", true);
    } finally {
      suiteRunning = false;
    }
  }

  function stopSuite() {
    suiteAborted = true;
    suiteRunning = false;
    suiteStepLabel = "Stopped";
    onNotify("Automated suite stopped");
  }

  const suiteSummary = $derived.by(() => {
    const c = current();
    const items: Array<{ label: string; state: "pass" | "warn" | "idle" }> = [
      {
        label: c.display_measured_hz ? `${c.display_measured_hz.toFixed(0)} Hz` : "Display Hz",
        state: c.display_measured_hz ? (refreshMismatch ? "warn" : "pass") : "idle",
      },
      {
        label: "Storage",
        state: c.storage_bench ? (c.storage_bench.passed ? "pass" : "warn") : "idle",
      },
      {
        label: "RAM",
        state: c.ram_sweep ? (c.ram_sweep.bit_errors === 0 ? "pass" : "warn") : "idle",
      },
      {
        label: "GPU 3D",
        state: c.gpu_sanity ? (c.gpu_sanity.passed ? "pass" : "warn") : "idle",
      },
      {
        label: "Wireless",
        state: c.wireless_check ? (c.wireless_check.passed ? "pass" : "warn") : "idle",
      },
      {
        label: "Thermal",
        state: c.thermal_stress ? (c.thermal_stress.passed ? "pass" : "warn") : "idle",
      },
      {
        label: "Webcam",
        state: c.webcam_passed === null ? "idle" : c.webcam_passed ? "pass" : "warn",
      },
      {
        label: "Audio/Mic",
        state: c.audio_mic_passed === null ? "idle" : c.audio_mic_passed ? "pass" : "warn",
      },
    ];
    return items;
  });
</script>

<div class="flex flex-col gap-6">
  <!-- Clean page header -->
  <header
    class="flex flex-wrap items-end justify-between gap-4 border-b border-[var(--border-hairline)] pb-6"
  >
    <div class="flex flex-col gap-1">
      <div class="flex items-center gap-3">
        <h1 class="text-[28px] leading-[1.15] font-normal tracking-[-0.02em] text-[var(--text-primary)]">
          Meetup tests
        </h1>
        {#if allChecksPassed}
          <span
            class="mono-telemetry inline-flex items-center gap-1.5 rounded-md border border-[var(--status-green-border)] bg-[var(--status-green-tint)] px-2.5 py-0.5 text-[12px]"
            style="color: var(--status-green);"
          >
            All core checks passed
          </span>
        {/if}
      </div>
      <p class="text-[14px] text-[var(--text-secondary)]">
        Automated hardware verification and physical meetup checks saved directly into reports and listing cards
      </p>
    </div>

    <button
      type="button"
      onclick={onOpenListingCard}
      class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
    >
      <Image size={16} strokeWidth={1.5} />
      <span>Listing card</span>
    </button>
  </header>

  <!-- One-Click Automated Meetup Suite -->
  <section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-col gap-0.5">
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Automated meetup suite
        </h2>
        <p class="text-[13px] text-[var(--text-secondary)]">
          Runs refresh rate, 32 MiB SSD speed, 64 MiB RAM sweep, WebGL2 GPU check, wireless radios, webcam liveness, and optional thermal/audio checks in one pass.
        </p>
      </div>

      {#if suiteRunning}
        <button
          type="button"
          onclick={stopSuite}
          class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-4 text-[13px] font-medium text-[var(--status-red)]"
        >
          <Square size={14} strokeWidth={1.75} />
          <span>Stop suite</span>
        </button>
      {:else}
        <button
          type="button"
          onclick={() => void runAutomatedSuite()}
          class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-4 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Play size={14} strokeWidth={1.75} />
          <span>Run automated checks</span>
        </button>
      {/if}
    </div>

    <div class="flex flex-wrap items-center gap-4 text-[12px] text-[var(--text-secondary)]">
      <label class="inline-flex cursor-pointer items-center gap-2 select-none">
        <input
          type="checkbox"
          bind:checked={includeThermalBurst}
          disabled={suiteRunning}
          class="accent-[var(--text-primary)]"
        />
        <span>Include 15s thermal burst</span>
      </label>
      <label class="inline-flex cursor-pointer items-center gap-2 select-none">
        <input
          type="checkbox"
          bind:checked={includeWebcamCheck}
          disabled={suiteRunning}
          class="accent-[var(--text-primary)]"
        />
        <span>Include webcam liveness</span>
      </label>
      <label class="inline-flex cursor-pointer items-center gap-2 select-none">
        <input
          type="checkbox"
          bind:checked={includeAudioChirp}
          disabled={suiteRunning}
          class="accent-[var(--text-primary)]"
        />
        <span>Include speaker-to-mic chirp</span>
      </label>
    </div>

    {#if suiteRunning}
      <div class="flex flex-col gap-2">
        <div class="mono-telemetry flex items-center justify-between text-[12px] text-[var(--text-secondary)]">
          <span>{suiteStepLabel}</span>
          <span>{suiteProgress}%</span>
        </div>
        <div class="h-2 w-full overflow-hidden rounded bg-[var(--bg-canvas)]">
          <div
            class="h-full bg-[var(--status-green)] transition-all duration-200"
            style="width: {suiteProgress}%;"
          ></div>
        </div>
      </div>
    {/if}

    <div class="flex flex-wrap gap-2">
      {#each suiteSummary as item (item.label)}
        <span
          class="mono-telemetry inline-flex items-center rounded-md border px-2.5 py-1 text-[11px]"
          style={item.state === "pass"
            ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
            : item.state === "warn"
              ? "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"
              : "border-color: var(--border-hairline); background: var(--bg-canvas); color: var(--text-muted);"}
        >
          {item.label}
        </span>
      {/each}
    </div>
  </section>

  <!-- Automated Hardware Tests: Storage + GPU -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <StorageBenchTester
      bind:this={storageRef}
      savedResult={current().storage_bench ?? null}
      onSaveResult={(res) => updateField("storage_bench", res)}
      {onNotify}
    />
    <GpuSanityTester
      bind:this={gpuRef}
      savedResult={current().gpu_sanity ?? null}
      onSaveResult={(res) => updateField("gpu_sanity", res)}
      {onNotify}
    />
  </div>

  <!-- Automated Hardware Tests: RAM + Wireless -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <RamSweepTester
      bind:this={ramRef}
      savedResult={current().ram_sweep ?? null}
      onSaveResult={(res) => updateField("ram_sweep", res)}
      {onNotify}
    />
    <WirelessLiveTester
      bind:this={wirelessRef}
      savedResult={current().wireless_check ?? null}
      onSaveResult={(res) => updateField("wireless_check", res)}
      {onNotify}
    />
  </div>

  <!-- Live Thermal Stress & Power Drain -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <ThermalStressTester
      bind:this={thermalRef}
      savedResult={current().thermal_stress ?? null}
      onSaveResult={(res) => updateField("thermal_stress", res)}
      {onNotify}
    />
    <PowerDrainTester
      savedResult={current().power_drain ?? null}
      onSaveResult={(res) => updateField("power_drain", res)}
      {onNotify}
    />
  </div>

  <!-- Ports Hot-Plug + Condition Notes -->
  <div class="flex flex-col gap-3">
    <PortHotplugTester
      portsChecked={current().ports_checked}
      verifiedUsbPorts={current().usb_ports_verified ?? []}
      onTogglePort={togglePortItem}
      onAutoVerifyPort={autoVerifyPort}
      onRecordUsbPort={recordUsbPort}
      {onNotify}
    />

    <input
      type="text"
      value={current().notes ?? ""}
      oninput={(e) => updateField("notes", e.currentTarget.value || null)}
      placeholder="Physical condition notes (scratches, hinge play, sticker marks)"
      class="h-10 w-full rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-4 text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--border-strong)] focus:outline-none"
    />
  </div>

  <!-- Display Dead Pixel, Auto Refresh & Touchscreen -->
  <section class="surface-lit flex flex-col justify-between gap-4 rounded-xl p-6">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Display panel, refresh rate &amp; digitizer
        </h2>
        {#if current().display_measured_hz}
          <span
            class="mono-telemetry rounded border px-2 py-0.5 text-[11px]"
            style={refreshMismatch
              ? "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"
              : "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"}
          >
            {current().display_measured_hz?.toFixed(0)} Hz{expectedRefreshHz ? ` / ${expectedRefreshHz} Hz EDID` : ""}
          </span>
        {/if}
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={() =>
            updateField("dead_pixels_passed", current().dead_pixels_passed === true ? null : true)
          }
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1 rounded-lg border px-3 text-[12px] font-medium {current()
            .dead_pixels_passed === true
            ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
            : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
        >
          <CheckCircle2 size={16} strokeWidth={1.5} />
          <span>Pass</span>
        </button>
        <button
          type="button"
          onclick={() =>
            updateField(
              "dead_pixels_passed",
              current().dead_pixels_passed === false ? null : false,
            )
          }
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1 rounded-lg border px-3 text-[12px] font-medium {current()
            .dead_pixels_passed === false
            ? 'border-[var(--status-red-border)] bg-[var(--status-red-tint)] text-[var(--status-red)]'
            : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
        >
          <AlertTriangle size={16} strokeWidth={1.5} />
          <span>Issue</span>
        </button>
      </div>
    </div>

    <p class="text-[13px] leading-[1.5] text-[var(--text-secondary)]">
      Measure real delivered refresh rate automatically against EDID spec, inspect fullscreen solid colors for dead sub-pixels or IPS bleed, or sweep a touchscreen digitizer grid.
    </p>

    <div class="flex flex-wrap items-center gap-2">
      <button
        type="button"
        onclick={() => (showDeadPixelModal = true)}
        class="pressable inline-flex h-9 cursor-pointer items-center rounded-lg bg-[var(--accent-btn-bg)] px-4 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
      >
        Dead pixel cycler
      </button>
      <button
        type="button"
        disabled={measuringHz}
        onclick={() => void measureInlineRefreshHz()}
        class="pressable inline-flex h-9 cursor-pointer items-center rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)] disabled:opacity-50"
      >
        {measuringHz ? "Measuring Hz" : "Auto-measure Hz"}
      </button>
      <button
        type="button"
        onclick={() => (showDisplayMotionModal = true)}
        class="pressable inline-flex h-9 cursor-pointer items-center rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-[13px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
      >
        Motion bars
      </button>
      <button
        type="button"
        onclick={() => (showTouchscreenModal = true)}
        class="pressable inline-flex h-9 cursor-pointer items-center rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-[13px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
      >
        {current().touchscreen_passed === true
          ? "Touchscreen: Passed"
          : current().touchscreen_passed === false
            ? "Touchscreen: Dead zone"
            : "Touchscreen grid"}
      </button>
    </div>
  </section>

  <!-- Keyboard & Chatter Tester -->
  <KeyboardTester
    status={current().keyboard_passed}
    onSetStatus={(val) => updateField("keyboard_passed", val)}
  />

  <!-- Audio/Mic & Webcam/Trackpad -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <AudioMicTester
      bind:this={audioRef}
      status={current().audio_mic_passed}
      savedLoopback={current().audio_loopback ?? null}
      onSetStatus={(val) => updateField("audio_mic_passed", val)}
      onSaveLoopback={(res) => updateField("audio_loopback", res)}
      {onNotify}
    />
    <WebcamTrackpadTester
      bind:this={webcamRef}
      status={current().webcam_passed}
      onSetStatus={(val) => updateField("webcam_passed", val)}
      {onNotify}
    />
  </div>
</div>

{#if showDeadPixelModal}
  <DeadPixelModal
    onFinish={(passed) => {
      showDeadPixelModal = false;
      if (passed !== null) {
        updateField("dead_pixels_passed", passed);
      }
    }}
  />
{/if}

{#if showDisplayMotionModal}
  <DisplayMotionModal
    onFinish={(hz) => {
      showDisplayMotionModal = false;
      if (hz !== null) {
        updateField("display_measured_hz", hz);
        onNotify(`Recorded display refresh: ${hz} Hz`, true);
      }
    }}
  />
{/if}

{#if showTouchscreenModal}
  <TouchscreenModal
    onFinish={(passed) => {
      showTouchscreenModal = false;
      if (passed !== null) {
        updateField("touchscreen_passed", passed);
      }
    }}
  />
{/if}
