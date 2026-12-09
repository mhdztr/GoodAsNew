<script lang="ts">
  import { AlertTriangle, CheckCircle2, ClipboardCheck, Monitor } from "lucide-svelte";
  import type { PhysicalChecklist } from "../types";
  import AudioMicTester from "./AudioMicTester.svelte";
  import DeadPixelModal from "./DeadPixelModal.svelte";
  import KeyboardTester from "./KeyboardTester.svelte";
  import ThermalStressTester from "./ThermalStressTester.svelte";
  import WebcamTrackpadTester from "./WebcamTrackpadTester.svelte";

  interface Props {
    checklist: PhysicalChecklist | null;
    onSaveChecklist: (next: PhysicalChecklist) => void;
  }

  let { checklist, onSaveChecklist }: Props = $props();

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

  function updateField<K extends keyof PhysicalChecklist>(key: K, val: PhysicalChecklist[K]) {
    onSaveChecklist({ ...current(), [key]: val });
  }

  function togglePortItem(item: string) {
    const cur = current();
    const exists = cur.ports_checked.includes(item);
    const nextPorts = exists
      ? cur.ports_checked.filter((p) => p !== item)
      : [...cur.ports_checked, item];
    onSaveChecklist({ ...cur, ports_checked: nextPorts });
  }
</script>

<div class="flex flex-col gap-4">
  <!-- Physical Port & Body Checklist -->
  <section
    class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
  >
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <ClipboardCheck size={16} strokeWidth={1.5} class="text-[var(--text-secondary)]" />
        <h3 class="text-sm font-semibold text-[var(--text-primary)]">
          Physical meetup checklist (saved into exports &amp; listing card)
        </h3>
      </div>

      <span class="mono-telemetry text-xs text-[var(--text-muted)]">
        {current().ports_checked.length} / {PORT_AND_BODY_ITEMS.length} physical items checked
      </span>
    </div>

    <div class="flex flex-wrap gap-2">
      {#each PORT_AND_BODY_ITEMS as item (item)}
        {@const checked = current().ports_checked.includes(item)}
        <button
          type="button"
          onclick={() => togglePortItem(item)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-medium {checked
            ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
            : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
        >
          {#if checked}
            <CheckCircle2 size={13} strokeWidth={1.5} />
          {/if}
          <span>{item}</span>
        </button>
      {/each}
    </div>

    <input
      type="text"
      value={current().notes ?? ""}
      oninput={(e) => updateField("notes", e.currentTarget.value || null)}
      placeholder="Optional physical condition notes (e.g., light lid scuff, original box included)"
      class="h-9 w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--border-strong)] focus:outline-none"
    />
  </section>

  <!-- Display Dead Pixel Tester & 20s Thermal/Fan Check -->
  <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
    <section
      class="flex flex-col justify-between gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <Monitor size={16} strokeWidth={1.5} class="text-[var(--text-secondary)]" />
          <h3 class="text-sm font-semibold text-[var(--text-primary)]">
            Dead pixel &amp; backlight bleed test
          </h3>
        </div>

        <div class="flex items-center gap-1.5">
          <button
            type="button"
            onclick={() =>
              updateField("dead_pixels_passed", current().dead_pixels_passed === true ? null : true)
            }
            class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2 text-xs font-medium {current()
              .dead_pixels_passed === true
              ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
              : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
          >
            <CheckCircle2 size={13} strokeWidth={1.5} />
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
            class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2 text-xs font-medium {current()
              .dead_pixels_passed === false
              ? 'border-[var(--status-red-border)] bg-[var(--status-red-tint)] text-[var(--status-red)]'
              : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
          >
            <AlertTriangle size={13} strokeWidth={1.5} />
            <span>Issue</span>
          </button>
        </div>
      </div>

      <p class="text-xs text-[var(--text-secondary)]">
        Opens a fullscreen color cycler (pure black, white, RGB, 50% gray, and 8-step grayscale)
        to spot dead pixels, IPS backlight bleed, or OLED burn-in.
      </p>

      <div>
        <button
          type="button"
          onclick={() => (showDeadPixelModal = true)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-xs font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Monitor size={14} strokeWidth={1.5} />
          <span>Launch fullscreen cycler</span>
        </button>
      </div>
    </section>

    <ThermalStressTester />
  </div>

  <!-- Full-width Keyboard & Chatter Tester -->
  <KeyboardTester
    status={current().keyboard_passed}
    onSetStatus={(val) => updateField("keyboard_passed", val)}
  />

  <!-- Audio/Mic & Webcam/Trackpad -->
  <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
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
