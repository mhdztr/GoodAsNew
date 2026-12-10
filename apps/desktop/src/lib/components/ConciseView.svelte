<script lang="ts">
  import { Lock } from "lucide-svelte";
  import {
    formatBytes,
    formatFixability,
    formatHours,
    formatMwh,
    formatStorageCapacity,
    formatTbw,
    plural,
  } from "../format";
  import type { FindingSeverity, SystemReport, Verdict } from "../types";

  interface Props {
    report: SystemReport;
    verdict: Verdict;
    onOpenDeepDive: (category: string) => void;
  }

  let { report, verdict, onOpenDeepDive }: Props = $props();

  function severityColor(sev: FindingSeverity): string {
    switch (sev) {
      case "critical":
        return "var(--status-red)";
      case "warning":
        return "var(--status-yellow)";
      case "positive":
        return "var(--status-green)";
      case "info":
        return "var(--text-muted)";
    }
  }

  function isFieldLocked(prefix: string): boolean {
    return report.probe_meta.locked_metrics.some((m) => m.field_path.startsWith(prefix));
  }

  // Stat 1: Battery
  const batteryPct = $derived(
    report.battery?.health_percent !== null && report.battery?.health_percent !== undefined
      ? Math.max(0, Math.min(100, report.battery.health_percent))
      : null,
  );
  const batteryMain = $derived.by(() => {
    if (!report.battery) return "AC only";
    if (!report.battery.present) return "Missing";
    return batteryPct !== null ? `${batteryPct.toFixed(1)}%` : "Present";
  });
  const batterySub = $derived.by(() => {
    if (!report.battery) return "No internal battery";
    if (!report.battery.present) return "Connector or rail unverified";
    const cap = `${formatMwh(report.battery.full_charge_capacity_mwh)} / ${formatMwh(report.battery.design_capacity_mwh)}`;
    const cyc =
      report.battery.cycle_count !== null
        ? plural(report.battery.cycle_count, "cycle")
        : "cycles unverified";
    return `${cap} · ${cyc}`;
  });
  const batteryAccent = $derived.by(() => {
    if (!report.battery) return "var(--text-secondary)";
    if (!report.battery.present) return "var(--status-red)";
    if (batteryPct === null) return "var(--text-secondary)";
    if (batteryPct >= 80) return "var(--status-green)";
    if (batteryPct >= 60) return "var(--status-yellow)";
    return "var(--status-red)";
  });

  // Stat 2: Memory
  const memorySub = $derived.by(() => {
    const spec = report.memory.memory_type
      ? `${report.memory.memory_type}${report.memory.speed_mts ? `-${report.memory.speed_mts}` : ""}`
      : "RAM";
    if (report.memory.is_soldered_only) return `${spec} · Soldered (0 open)`;
    if (report.memory.total_slots !== null && report.memory.occupied_slots !== null) {
      const free =
        report.memory.free_slots ?? Math.max(0, report.memory.total_slots - report.memory.occupied_slots);
      return `${spec} · ${report.memory.occupied_slots}/${report.memory.total_slots} slots (${free} open)`;
    }
    if (isFieldLocked("memory")) return `${spec} · Slot map locked`;
    return `${spec} · ${report.memory.channel_mode ?? "Channel unknown"}`;
  });

  // Stat 3: Ownership
  const lockDetected = $derived(
    report.security.mdm_enrolled === true ||
      report.security.autopilot_or_dep === true ||
      report.security.activation_lock === true ||
      report.security.computrace_active === true,
  );
  const ownershipMain = $derived(
    lockDetected ? "Locked" : report.security.mdm_enrolled === false ? "Clear" : "Unverified",
  );
  const ownershipSub = $derived.by(() => {
    if (lockDetected) return "Enterprise MDM or hardware lock active";
    const tpm = report.security.tpm_present ? (report.security.tpm_version ?? "TPM") : "No TPM";
    const sb =
      report.security.secure_boot === true
        ? "Secure Boot on"
        : report.security.secure_boot === false
          ? "Secure Boot off"
          : "Secure Boot unverified";
    return `${tpm} · ${sb}`;
  });
  const ownershipColor = $derived(
    lockDetected
      ? "var(--status-red)"
      : report.security.mdm_enrolled === false
        ? "var(--status-green)"
        : "var(--text-secondary)",
  );

  // Calibrated 5-axis Subsystem Telemetry Track (computed directly from real hardware telemetry)
  interface CalibrationTrack {
    category: string;
    label: string;
    ratio: number; // 0..1
    color: string;
    readout: string;
  }

  const tracks = $derived.by<CalibrationTrack[]>(() => {
    const batRatio = !report.battery
      ? 1
      : !report.battery.present
        ? 0.08
        : batteryPct !== null
          ? Math.max(0.08, batteryPct / 100)
          : 0.7;

    const d0 = report.storage[0];
    const storHealth = d0?.smart?.remaining_life_percent;
    const storTemp = d0?.smart?.temperature_c;
    const storMediaBad = report.storage.some(
      (d) => d.smart?.passed === false || (d.smart?.media_errors ?? 0) > 0,
    );
    const storRatio =
      report.storage.length === 0
        ? 0.1
        : storMediaBad
          ? 0.12
          : storHealth !== null && storHealth !== undefined
            ? Math.max(0.08, storHealth / 100)
            : storTemp !== null && storTemp !== undefined && storTemp >= 70
              ? 0.62
              : 0.88;
    const storColor = storMediaBad
      ? "var(--status-red)"
      : (storHealth ?? 100) <= 35 || (storTemp ?? 0) >= 68
        ? "var(--status-yellow)"
        : "var(--status-green)";
    const storReadout =
      report.storage.length === 0
        ? "No drive"
        : `${formatStorageCapacity(d0.capacity_bytes)}${storHealth !== null && storHealth !== undefined ? ` · ${storHealth}%` : ""}${storTemp !== null && storTemp !== undefined ? ` · ${storTemp}°C` : ""}`;

    const gib = report.memory.total_bytes / (1024 * 1024 * 1024);
    const memRatio = gib >= 16 ? 0.92 : gib >= 8 ? (report.memory.is_soldered_only ? 0.45 : 0.72) : 0.3;
    const memColor =
      gib <= 8 && report.memory.is_soldered_only ? "var(--status-yellow)" : "var(--status-green)";
    const memReadout = formatBytes(report.memory.total_bytes);

    const gpuFault = report.gpus.some((g) => !g.healthy);
    const cpuTemp = report.thermals.cpu_temp_c;
    const thermalRatio = gpuFault
      ? 0.12
      : cpuTemp === null
        ? 0.85
        : cpuTemp >= 85
          ? 0.35
          : cpuTemp >= 70
            ? 0.65
            : 0.92;
    const thermalColor = gpuFault
      ? "var(--status-red)"
      : (cpuTemp ?? 0) >= 75
        ? "var(--status-yellow)"
        : "var(--status-green)";
    const thermalReadout = gpuFault
      ? "GPU fault"
      : `${plural(report.gpus.length, "GPU")}${cpuTemp !== null ? ` · ${cpuTemp.toFixed(0)}°C` : ""}`;

    const ownRatio = lockDetected ? 0.08 : report.security.mdm_enrolled === false ? 0.98 : 0.65;

    return [
      {
        category: "battery",
        label: "Battery",
        ratio: batRatio,
        color: !report.battery ? "var(--text-secondary)" : batteryAccent,
        readout: batteryMain,
      },
      {
        category: "storage",
        label: "Storage",
        ratio: storRatio,
        color: storColor,
        readout: storReadout,
      },
      {
        category: "memory",
        label: "Memory",
        ratio: memRatio,
        color: memColor,
        readout: memReadout,
      },
      {
        category: "gpu",
        label: "Thermals & GPU",
        ratio: thermalRatio,
        color: thermalColor,
        readout: thermalReadout,
      },
      {
        category: "security",
        label: "Ownership",
        ratio: ownRatio,
        color: ownershipColor,
        readout: ownershipMain,
      },
    ];
  });

  const freeStorageBays = $derived(
    report.expansion_slots.filter(
      (s) => s.available && (s.slot_type === "m2_nvme" || s.slot_type === "sata_25"),
    ),
  );
</script>

<div class="flex flex-col gap-8">
  <!-- Row 1: 3 Pure Stat Plates -->
  <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
    <button
      type="button"
      onclick={() => onOpenDeepDive("battery")}
      class="surface-lit pressable flex cursor-pointer flex-col gap-2 rounded-xl p-5 text-left hover:border-[var(--border-strong)]"
    >
      <span class="text-[13px] text-[var(--text-secondary)]">Battery health</span>
      <span class="mono-telemetry text-[32px] leading-none font-normal text-[var(--text-primary)]">
        {batteryMain}
      </span>
      <span class="mono-telemetry truncate text-[12px]" style="color: {batteryAccent};">
        {batterySub}
      </span>
    </button>

    <button
      type="button"
      onclick={() => onOpenDeepDive("memory")}
      class="surface-lit pressable flex cursor-pointer flex-col gap-2 rounded-xl p-5 text-left hover:border-[var(--border-strong)]"
    >
      <span class="text-[13px] text-[var(--text-secondary)]">Memory</span>
      <span class="mono-telemetry text-[32px] leading-none font-normal text-[var(--text-primary)]">
        {formatBytes(report.memory.total_bytes)}
      </span>
      <span class="mono-telemetry truncate text-[12px] text-[var(--text-secondary)]">
        {memorySub}
      </span>
    </button>

    <button
      type="button"
      onclick={() => onOpenDeepDive("security")}
      class="surface-lit pressable flex cursor-pointer flex-col gap-2 rounded-xl p-5 text-left hover:border-[var(--border-strong)]"
    >
      <span class="text-[13px] text-[var(--text-secondary)]">Ownership</span>
      <span
        class="mono-telemetry text-[32px] leading-none font-normal"
        style="color: {lockDetected ? 'var(--status-red)' : 'var(--text-primary)'};"
      >
        {ownershipMain}
      </span>
      <span class="mono-telemetry truncate text-[12px]" style="color: {ownershipColor};">
        {ownershipSub}
      </span>
    </button>
  </div>

  <!-- Row 2: Asymmetric Telemetry Instrument (left) + Open Findings Ledger (right) -->
  <div class="grid grid-cols-1 gap-8 lg:grid-cols-12">
    <!-- Left: Calibrated Subsystem Track Chart + Drives / Slot Ledger -->
    <section class="surface-lit flex flex-col gap-6 rounded-xl p-6 lg:col-span-7">
      <div class="flex items-baseline justify-between gap-2">
        <h2 class="text-[15px] font-medium text-[var(--text-primary)]">
          Subsystem calibration
        </h2>
        <span class="mono-telemetry text-[11px] text-[var(--text-muted)]">0 · 50 · 100</span>
      </div>

      <div class="flex flex-col gap-4">
        {#each tracks as track (track.category)}
          <button
            type="button"
            onclick={() => onOpenDeepDive(track.category)}
            class="group flex cursor-pointer flex-col gap-1 text-left"
          >
            <div class="flex items-baseline justify-between gap-2">
              <span
                class="text-[13px] font-medium text-[var(--text-secondary)] group-hover:text-[var(--text-primary)]"
              >
                {track.label}
              </span>
              <span class="mono-telemetry text-[12px] text-[var(--text-primary)]">
                {track.readout}
              </span>
            </div>

            <!-- Calibrated vernier track with quarter scale ticks -->
            <div class="relative h-2 w-full overflow-hidden rounded bg-[var(--bg-canvas)]">
              <div
                class="pointer-events-none absolute inset-y-0 left-1/4 w-px bg-[var(--border-hairline)]"
              ></div>
              <div
                class="pointer-events-none absolute inset-y-0 left-1/2 w-px bg-[var(--border-hairline)]"
              ></div>
              <div
                class="pointer-events-none absolute inset-y-0 left-3/4 w-px bg-[var(--border-hairline)]"
              ></div>
              <div
                class="bar-fill h-full w-full rounded"
                style="transform: scaleX({Math.max(0.03, Math.min(1, track.ratio))}); background: {track.color};"
              ></div>
            </div>
          </button>
        {/each}
      </div>

      <!-- Hairline Storage & Memory Slots Ledger -->
      <div class="flex flex-col gap-4 border-t border-[var(--border-hairline)] pt-5">
        <div class="flex items-baseline justify-between gap-2">
          <h3 class="text-[13px] font-medium text-[var(--text-primary)]">
            Storage &amp; memory bays
          </h3>
          <button
            type="button"
            onclick={() => onOpenDeepDive("storage")}
            class="cursor-pointer text-[12px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
          >
            Inspect drives
          </button>
        </div>

        {#if report.storage.length === 0}
          <p class="text-[13px] text-[var(--text-muted)]">No internal storage drives detected</p>
        {:else}
          <div class="divide-y divide-[var(--border-hairline)]">
            {#each report.storage as drive (drive.device_id)}
              <div class="flex flex-wrap items-baseline justify-between gap-2 py-2.5 first:pt-0 last:pb-0">
                <div class="flex min-w-0 flex-col">
                  <span class="truncate text-[13px] font-medium text-[var(--text-primary)]">
                    {drive.model}
                  </span>
                  <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
                    {formatStorageCapacity(drive.capacity_bytes)} · {drive.protocol.toUpperCase()}
                    {#if drive.pcie_gen}
                      Gen{drive.pcie_gen}
                    {/if}
                    {#if drive.pcie_lanes_current && drive.pcie_lanes_max}
                      x{drive.pcie_lanes_current}/{drive.pcie_lanes_max}
                    {/if}
                  </span>
                </div>

                <div class="mono-telemetry flex items-center gap-3 text-[12px] text-[var(--text-secondary)]">
                  {#if drive.smart?.remaining_life_percent !== null && drive.smart?.remaining_life_percent !== undefined}
                    <span>{drive.smart.remaining_life_percent}% left</span>
                  {/if}
                  {#if drive.smart?.total_bytes_written !== null && drive.smart?.total_bytes_written !== undefined}
                    <span>{formatTbw(drive.smart.total_bytes_written)}</span>
                  {/if}
                  {#if drive.smart?.power_on_hours !== null && drive.smart?.power_on_hours !== undefined}
                    <span>{formatHours(drive.smart.power_on_hours)}</span>
                  {/if}
                  {#if drive.smart?.temperature_c !== null && drive.smart?.temperature_c !== undefined}
                    <span>{drive.smart.temperature_c}°C</span>
                  {/if}
                  {#if isFieldLocked(`storage.${drive.device_id.replace("/dev/", "")}`)}
                    <span class="inline-flex items-center gap-1 text-[var(--text-muted)]">
                      <Lock size={16} strokeWidth={1.5} />
                      <span>SMART locked</span>
                    </span>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        {/if}

        {#if report.memory.slots.length > 0 || freeStorageBays.length > 0}
          <div class="flex flex-wrap gap-2 pt-1">
            {#each report.memory.slots as slot (slot.locator)}
              <span
                class="mono-telemetry inline-flex items-center gap-2 rounded-md border px-2.5 py-1 text-[12px] {slot.populated
                  ? 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'
                  : 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'}"
              >
                <span>{slot.locator}</span>
                <span>{slot.populated ? formatBytes(slot.capacity_bytes) : "Open slot"}</span>
              </span>
            {/each}

            {#each freeStorageBays as bay (bay.name)}
              <span
                class="mono-telemetry inline-flex items-center rounded-md border border-[var(--status-green-border)] bg-[var(--status-green-tint)] px-2.5 py-1 text-[12px] text-[var(--status-green)]"
              >
                {bay.name} open
              </span>
            {/each}
          </div>
        {/if}
      </div>
    </section>

    <!-- Right: Open Typographic Inspection Notes (no outer box) -->
    <section class="flex flex-col lg:col-span-5">
      <div class="flex items-baseline justify-between gap-2 border-b border-[var(--border-hairline)] pb-3">
        <h2 class="text-[15px] font-medium text-[var(--text-primary)]">Inspection notes</h2>
        <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
          {plural(verdict.findings.length, "checkpoint")}
        </span>
      </div>

      {#if verdict.findings.length === 0}
        <p class="py-4 text-[14px] text-[var(--text-secondary)]">
          No findings recorded for this scan
        </p>
      {:else}
        <ul class="divide-y divide-[var(--border-hairline)]">
          {#each verdict.findings as finding (finding.id + finding.title)}
            {@const fixLabel = formatFixability(finding.fixability)}
            <li class="flex items-start gap-3 py-4">
              <div class="flex w-4 shrink-0 justify-center pt-1.5">
                <span
                  class="h-2 w-2 rounded-full"
                  style="background: {severityColor(finding.severity)};"
                ></span>
              </div>

              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-baseline justify-between gap-2">
                  <span class="text-[14px] font-medium text-[var(--text-primary)]">
                    {finding.title}
                  </span>
                  {#if fixLabel}
                    <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
                      {fixLabel}
                    </span>
                  {/if}
                </div>
                <p class="mt-1 text-[13px] leading-[1.55] text-[var(--text-secondary)]">
                  {finding.detail}
                </p>
                {#if finding.leverage_note}
                  <p
                    class="mt-2 border-l-2 border-[var(--border-strong)] pl-3 text-[13px] font-medium text-[var(--text-primary)]"
                  >
                    {finding.leverage_note}
                  </p>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>

  <!-- Row 3: Flat Ruled Platform Strip -->
  <section
    class="grid grid-cols-1 gap-6 border-y border-[var(--border-hairline)] py-5 sm:grid-cols-2 lg:grid-cols-4"
  >
    <button
      type="button"
      onclick={() => onOpenDeepDive("cpu")}
      class="flex cursor-pointer flex-col gap-1 text-left hover:opacity-80"
    >
      <span class="text-[12px] text-[var(--text-muted)]">Processor</span>
      <span class="truncate text-[14px] font-medium text-[var(--text-primary)]">
        {report.cpu.model ?? "Unknown CPU"}
      </span>
      <span class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
        {report.cpu.physical_cores ?? "?"}C / {report.cpu.logical_threads ?? "?"}T
        {#if report.thermals.cpu_temp_c !== null}
          · {report.thermals.cpu_temp_c.toFixed(0)}°C idle
        {/if}
      </span>
    </button>

    <button
      type="button"
      onclick={() => onOpenDeepDive("gpu")}
      class="flex cursor-pointer flex-col gap-1 text-left hover:opacity-80"
    >
      <span class="text-[12px] text-[var(--text-muted)]">Graphics</span>
      {#if report.gpus.length === 0}
        <span class="text-[14px] text-[var(--text-secondary)]">None detected</span>
      {:else}
        <span class="truncate text-[14px] font-medium text-[var(--text-primary)]">
          {report.gpus.map((g) => g.name).join(" + ")}
        </span>
        <span
          class="mono-telemetry text-[12px]"
          style={report.gpus.some((g) => !g.healthy)
            ? "color: var(--status-red);"
            : "color: var(--text-secondary);"}
        >
          {report.gpus.some((g) => !g.healthy)
            ? `Fault (Code ${report.gpus.find((g) => !g.healthy)?.error_code ?? "?"})`
            : `${plural(report.gpus.length, "GPU")} healthy`}
        </span>
      {/if}
    </button>

    <button
      type="button"
      onclick={() => onOpenDeepDive("display")}
      class="flex cursor-pointer flex-col gap-1 text-left hover:opacity-80"
    >
      <span class="text-[12px] text-[var(--text-muted)]">Display (EDID)</span>
      {#if report.displays.length === 0}
        <span class="text-[14px] text-[var(--text-secondary)]">None detected</span>
      {:else}
        {@const primary = report.displays.find((d) => d.is_internal) ?? report.displays[0]}
        <span class="mono-telemetry truncate text-[14px] font-medium text-[var(--text-primary)]">
          {primary.panel_model_id ?? primary.name}
        </span>
        <span class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
          {primary.resolution_px
            ? `${primary.resolution_px[0]}x${primary.resolution_px[1]}`
            : "Resolution unknown"}
          {primary.refresh_hz ? ` @ ${primary.refresh_hz.toFixed(0)} Hz` : ""}
          {primary.bit_depth ? ` · ${primary.bit_depth}-bit` : ""}
        </span>
      {/if}
    </button>

    <button
      type="button"
      onclick={() => onOpenDeepDive("network")}
      class="flex cursor-pointer flex-col gap-1 text-left hover:opacity-80"
    >
      <span class="text-[12px] text-[var(--text-muted)]">Connectivity</span>
      <span class="truncate text-[14px] font-medium text-[var(--text-primary)]">
        {report.network.wifi_adapter ?? report.network.ethernet_adapter ?? "No NIC detected"}
      </span>
      <span class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
        {report.network.wifi_standard ?? "Standard unverified"}
        {report.network.mac_addresses.length > 0
          ? ` · ${report.network.mac_addresses[0]}`
          : ""}
      </span>
    </button>
  </section>
</div>
