<script lang="ts">
  import { AlertTriangle, CheckCircle2, Image } from "lucide-svelte";
  import { plural } from "../format";
  import type { PhysicalChecklist } from "../types";
  import AudioMicTester from "./AudioMicTester.svelte";
  import DeadPixelModal from "./DeadPixelModal.svelte";
  import DisplayMotionModal from "./DisplayMotionModal.svelte";
  import KeyboardTester from "./KeyboardTester.svelte";
  import PowerDrainTester from "./PowerDrainTester.svelte";
  import RamSweepTester from "./RamSweepTester.svelte";
  import ThermalStressTester from "./ThermalStressTester.svelte";
  import TouchscreenModal from "./TouchscreenModal.svelte";
  import WebcamTrackpadTester from "./WebcamTrackpadTester.svelte";

  interface Props {
    checklist: PhysicalChecklist | null;
    onSaveChecklist: (next: PhysicalChecklist) => void;
    onOpenListingCard: () => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { checklist, onSaveChecklist, onOpenListingCard, onNotify }: Props = $props();

  const PORT_AND_BODY_ITEMS = [
    "USB-A ports",
    "USB-C / charging",
    "HDMI / DisplayPort",
    "3.5mm audio jack",
    "SD card slot",
    "Hinges firm",
    "Chassis clean",
    "OEM charger",
  ];

  let showDeadPixelModal = $state(false);
  let showDisplayMotionModal = $state(false);
  let showTouchscreenModal = $state(false);

  function current(): PhysicalChecklist {
    return (
      checklist ?? {
        dead_pixels_passed: null,
        keyboard_passed: null,
        audio_mic_passed: null,
        webcam_passed: null,
        ports_checked: [],
        notes: null,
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

  function updateField<K extends keyof PhysicalChecklist>(key: K, val: PhysicalChecklist[K]) {
    onSaveChecklist({ ...current(), [key]: val });
    if (key !== "notes") {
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
            All 4 checks passed
          </span>
        {/if}
      </div>
      <p class="text-[14px] text-[var(--text-secondary)]">
        Interactive physical hardware checks saved directly into exported reports and listing cards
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

  <!-- Physical Port & Body Checklist -->
  <section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
    <div class="flex flex-wrap items-baseline justify-between gap-2">
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Physical ports &amp; chassis checklist
      </h2>
      <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
        {current().ports_checked.length} / {plural(PORT_AND_BODY_ITEMS.length, "item")} checked
      </span>
    </div>

    <div class="flex flex-wrap gap-2">
      {#each PORT_AND_BODY_ITEMS as item (item)}
        {@const checked = current().ports_checked.includes(item)}
        <button
          type="button"
          onclick={() => togglePortItem(item)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border px-3 text-[13px] font-medium {checked
            ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
            : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
        >
          {#if checked}
            <CheckCircle2 size={16} strokeWidth={1.5} />
          {/if}
          <span>{item}</span>
        </button>
      {/each}
    </div>

    <input
      type="text"
      value={current().notes ?? ""}
      oninput={(e) => updateField("notes", e.currentTarget.value || null)}
      placeholder="Physical condition notes"
      class="h-9 w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--border-strong)] focus:outline-none"
    />
  </section>

  <!-- Display Dead Pixel Tester & 20s Thermal/Fan Check -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <section class="surface-lit flex flex-col justify-between gap-4 rounded-xl p-6">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Display dead pixel &amp; bleed
        </h2>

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

      <p class="text-[14px] leading-[1.5] text-[var(--text-secondary)]">
        Opens a fullscreen color cycler across black, white, RGB primaries, 50% gray, and 8-step
        grayscale to expose dead sub-pixels, IPS bleed, or OLED burn-in.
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
          onclick={() => (showDisplayMotionModal = true)}
          class="pressable inline-flex h-9 cursor-pointer items-center rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
        >
          {current().display_measured_hz
            ? `Refresh: ${current().display_measured_hz?.toFixed(0)} Hz`
            : "Refresh & motion"}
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

    <ThermalStressTester {onNotify} />
  </div>

  <!-- Live Battery Drain & RAM Integrity Sweep -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <PowerDrainTester
      savedResult={current().power_drain ?? null}
      onSaveResult={(res) => updateField("power_drain", res)}
      {onNotify}
    />
    <RamSweepTester
      savedResult={current().ram_sweep ?? null}
      onSaveResult={(res) => updateField("ram_sweep", res)}
      {onNotify}
    />
  </div>

  <!-- Keyboard & Chatter Tester -->
  <KeyboardTester
    status={current().keyboard_passed}
    onSetStatus={(val) => updateField("keyboard_passed", val)}
  />

  <!-- Audio/Mic & Webcam/Trackpad -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <AudioMicTester
      status={current().audio_mic_passed}
      onSetStatus={(val) => updateField("audio_mic_passed", val)}
    />
    <WebcamTrackpadTester
      status={current().webcam_passed}
      onSetStatus={(val) => updateField("webcam_passed", val)}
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
