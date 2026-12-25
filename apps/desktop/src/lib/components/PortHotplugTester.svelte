<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { CheckCircle2, Usb } from "lucide-svelte";
  import { probePortsSnapshot } from "../api";
  import type { PortsSnapshot, UsbPortCheck } from "../types";

  interface Props {
    portsChecked: string[];
    verifiedUsbPorts: UsbPortCheck[];
    onTogglePort: (label: string) => void;
    onAutoVerifyPort: (label: string) => void;
    onRecordUsbPort: (port: UsbPortCheck) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let {
    portsChecked,
    verifiedUsbPorts,
    onTogglePort,
    onAutoVerifyPort,
    onRecordUsbPort,
    onNotify,
  }: Props = $props();

  const AUTO_PORT_ITEMS = [
    "USB-A ports",
    "USB-C / charging",
    "HDMI / DisplayPort",
    "3.5mm audio jack",
    "SD card slot",
  ];
  const PHYSICAL_ITEMS = ["Hinges firm", "Chassis clean", "OEM charger"];

  let watching = $state(false);
  let snapshot = $state<PortsSnapshot | null>(null);
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  let baselineUsbIds = new Set<string>();
  let baselineDisplays = new Set<string>();
  let baselineAc: boolean | null = null;
  let baselineSd = 0;

  function formatSpeed(mbps: number | null): string {
    if (mbps === null) return "USB";
    if (mbps >= 1000) return `${(mbps / 1000).toFixed(0)} Gbps`;
    return `${mbps} Mbps`;
  }

  async function captureBaseline() {
    const snap = await probePortsSnapshot().catch(() => null);
    if (!snap) return;
    snapshot = snap;
    baselineUsbIds = new Set(snap.usb_devices.map((d) => d.id));
    baselineDisplays = new Set(snap.external_displays);
    baselineAc = snap.ac_connected;
    baselineSd = snap.sd_cards_present;

    if (snap.external_displays.length > 0 && !portsChecked.includes("HDMI / DisplayPort")) {
      onAutoVerifyPort("HDMI / DisplayPort");
    }
    if (snap.ac_connected === true && !portsChecked.includes("USB-C / charging")) {
      onAutoVerifyPort("USB-C / charging");
    }
    if (snap.sd_cards_present > 0 && !portsChecked.includes("SD card slot")) {
      onAutoVerifyPort("SD card slot");
    }
  }

  async function pollOnce() {
    const snap = await probePortsSnapshot().catch(() => null);
    if (!snap) return;
    snapshot = snap;

    for (const dev of snap.usb_devices) {
      if (!baselineUsbIds.has(dev.id)) {
        baselineUsbIds.add(dev.id);
        onRecordUsbPort({ label: dev.label, speed_mbps: dev.speed_mbps });
        onAutoVerifyPort("USB-A ports");
        onNotify(`USB hot-plug: ${dev.label} (${formatSpeed(dev.speed_mbps)})`, true);
      }
    }

    for (const disp of snap.external_displays) {
      if (!baselineDisplays.has(disp)) {
        baselineDisplays.add(disp);
        onAutoVerifyPort("HDMI / DisplayPort");
        onNotify(`External display connected (${disp})`, true);
      }
    }

    if (snap.ac_connected === true && baselineAc !== true) {
      baselineAc = true;
      onAutoVerifyPort("USB-C / charging");
      onNotify("AC / USB-C charger connection detected", true);
    }

    if (snap.sd_cards_present > baselineSd) {
      baselineSd = snap.sd_cards_present;
      onAutoVerifyPort("SD card slot");
      onNotify("SD / MMC card detected", true);
    }
  }

  async function toggleWatch() {
    if (watching) {
      stopWatch();
      return;
    }
    watching = true;
    await captureBaseline();
    pollTimer = setInterval(() => void pollOnce(), 1200);
    onNotify("Watching USB, display, SD, and charger hot-plug events");
  }

  function stopWatch() {
    watching = false;
    if (pollTimer) {
      clearInterval(pollTimer);
      pollTimer = null;
    }
  }

  onMount(() => {
    void captureBaseline();
  });

  onDestroy(() => {
    stopWatch();
  });
</script>

<section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <Usb size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Ports, hot-plug speed &amp; chassis
      </h2>
      <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
        {portsChecked.length} / {AUTO_PORT_ITEMS.length + PHYSICAL_ITEMS.length} checked
      </span>
    </div>

    <button
      type="button"
      onclick={toggleWatch}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-[12px] font-medium {watching
        ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
        : 'border-[var(--border-strong)] bg-[var(--bg-canvas)] text-[var(--text-primary)] hover:bg-[var(--bg-raised)]'}"
    >
      <span>{watching ? "Watching hot-plug (live)" : "Auto-detect hot-plug"}</span>
    </button>
  </div>

  <p class="text-[13px] text-[var(--text-secondary)]">
    Enable hot-plug watch and move a USB flash drive or charger across ports to verify each port and its link speed automatically. Click any chip to toggle manually.
  </p>

  <div class="flex flex-col gap-3">
    <div class="flex flex-wrap gap-2">
      {#each AUTO_PORT_ITEMS as item (item)}
        {@const checked = portsChecked.includes(item)}
        <button
          type="button"
          onclick={() => onTogglePort(item)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border px-3 text-[13px] font-medium {checked
            ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
            : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
        >
          {#if checked}
            <CheckCircle2 size={15} strokeWidth={1.5} />
          {/if}
          <span>{item}</span>
        </button>
      {/each}

      {#each PHYSICAL_ITEMS as item (item)}
        {@const checked = portsChecked.includes(item)}
        <button
          type="button"
          onclick={() => onTogglePort(item)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border px-3 text-[13px] font-medium {checked
            ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
            : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
        >
          {#if checked}
            <CheckCircle2 size={15} strokeWidth={1.5} />
          {/if}
          <span>{item}</span>
        </button>
      {/each}
    </div>

    {#if snapshot}
      <div class="mono-telemetry flex flex-wrap gap-3 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2 text-[11px] text-[var(--text-secondary)]">
        <span>USB devices: {snapshot.usb_devices.length}</span>
        <span>
          Ext displays: {snapshot.external_displays.length > 0 ? snapshot.external_displays.join(", ") : "none"}
        </span>
        <span>AC power: {snapshot.ac_connected === true ? "connected" : snapshot.ac_connected === false ? "battery" : "unknown"}</span>
        {#if verifiedUsbPorts.length > 0}
          <span style="color: var(--status-green);">
            Hot-plugged: {verifiedUsbPorts.map((p) => `${p.label} (${formatSpeed(p.speed_mbps)})`).join(", ")}
          </span>
        {/if}
      </div>
    {/if}
  </div>
</section>
