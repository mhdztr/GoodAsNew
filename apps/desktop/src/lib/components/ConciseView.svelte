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

  const batteryPct = $derived(
    report.battery?.health_percent !== null && report.battery?.health_percent !== undefined
      ? Math.max(0, Math.min(100, report.battery.health_percent))
      : null,
  );

  const batteryColor = $derived.by(() => {
    if (batteryPct === null) return "var(--text-muted)";
    if (batteryPct >= 80) return "var(--status-green)";
    if (batteryPct >= 60) return "var(--status-yellow)";
    return "var(--status-red)";
  });

  // 10 discrete cells for the physical battery pack schematic
  const batteryCells = $derived.by(() => {
    const filled = batteryPct !== null ? Math.round((batteryPct / 100) * 10) : 0;
    return Array.from({ length: 10 }, (_, idx) => idx < filled);
  });

  const freeStorageBays = $derived(
    report.expansion_slots.filter(
      (s) => s.available && (s.slot_type === "m2_nvme" || s.slot_type === "sata_25"),
    ),
  );

  const PIN_COUNT = 22;
</script>

<div class="flex flex-col gap-8">
  <!-- Band 1: Asymmetric Typographic Findings Ledger (left) + Unified Power & Ownership Plate (right) -->
  <div class="grid grid-cols-1 gap-8 lg:grid-cols-12">
    <section class="flex flex-col lg:col-span-7">
      <div class="flex items-baseline justify-between gap-2 border-b border-[var(--border-hairline)] pb-3">
        <h2 class="text-[15px] font-medium text-[var(--text-primary)]">
          Findings &amp; negotiation notes
        </h2>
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
              <div class="flex w-5 shrink-0 justify-center pt-1.5">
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
                <p class="mt-1 text-[14px] leading-[1.5] text-[var(--text-secondary)]">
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

    <!-- Right: Single Bench Plate (Battery Cell Pack + Ownership & Locks) -->
    <section class="bench-plate flex flex-col gap-6 self-start rounded-xl p-6 lg:col-span-5">
      <!-- Battery Pack -->
      <div class="flex flex-col gap-4">
        <div class="flex items-baseline justify-between gap-2">
          <h2 class="text-[14px] font-medium text-[var(--text-primary)]">Battery &amp; power</h2>
          <button
            type="button"
            onclick={() => onOpenDeepDive("battery")}
            class="cursor-pointer text-[12px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
          >
            Details
          </button>
        </div>

        {#if !report.battery}
          <p class="text-[13px] text-[var(--text-secondary)]">
            No internal battery reported (AC-powered or desktop chassis)
          </p>
        {:else if !report.battery.present}
          <p class="text-[14px] font-medium" style="color: var(--status-yellow);">
            Battery missing or disconnected
          </p>
          <p class="text-[13px] text-[var(--text-secondary)]">
            Inspect the internal battery connector and charging rail.
          </p>
        {:else}
          <div class="flex items-baseline justify-between gap-2">
            <span class="mono-telemetry text-[30px] leading-none font-medium text-[var(--text-primary)]">
              {batteryPct !== null ? `${batteryPct.toFixed(1)}%` : "Unknown"}
            </span>
            <span class="mono-telemetry text-[13px] text-[var(--text-secondary)]">
              {report.battery.cycle_count !== null
                ? plural(report.battery.cycle_count, "cycle")
                : "Cycles unverified"}
            </span>
          </div>

          <!-- Physical 10-cell battery pack schematic -->
          <div class="flex items-center gap-1" aria-label="Battery cell pack capacity visualization">
            <div
              class="flex flex-1 gap-1 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-canvas)] p-1"
            >
              {#each batteryCells as active, idx (idx)}
                <div
                  class="h-5 flex-1 rounded"
                  style={active
                    ? `background: ${batteryColor};`
                    : "background: var(--bg-raised); opacity: 0.45;"}
                ></div>
              {/each}
            </div>
            <div class="h-4 w-1 rounded-r bg-[var(--border-strong)]"></div>
          </div>

          <dl class="grid grid-cols-2 gap-x-4 gap-y-2 text-[13px]">
            <dt class="text-[var(--text-muted)]">Capacity</dt>
            <dd class="mono-telemetry text-right text-[var(--text-primary)]">
              {formatMwh(report.battery.full_charge_capacity_mwh)} / {formatMwh(
                report.battery.design_capacity_mwh,
              )}
            </dd>

            <dt class="text-[var(--text-muted)]">State</dt>
            <dd class="mono-telemetry text-right text-[var(--text-secondary)]">
              {report.battery.status.replace(/_/g, " ")}
              {#if report.battery.charge_percent !== null}
                · {report.battery.charge_percent.toFixed(0)}%
              {/if}
            </dd>

            {#if report.adapter}
              <dt class="text-[var(--text-muted)]">AC adapter</dt>
              <dd class="mono-telemetry text-right text-[var(--text-secondary)]">
                {#if report.adapter.connected}
                  {report.adapter.wattage_w ? `${report.adapter.wattage_w} W connected` : "Connected"}
                  {#if report.adapter.expected_wattage_w}
                    / {report.adapter.expected_wattage_w} W
                  {/if}
                {:else}
                  Unplugged
                {/if}
              </dd>
            {/if}
          </dl>
        {/if}
      </div>

      <!-- Ownership & Locks -->
      <div class="flex flex-col gap-3 border-t border-[var(--border-hairline)] pt-6">
        <div class="flex items-baseline justify-between gap-2">
          <h2 class="text-[14px] font-medium text-[var(--text-primary)]">Ownership &amp; locks</h2>
          <button
            type="button"
            onclick={() => onOpenDeepDive("security")}
            class="cursor-pointer text-[12px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
          >
            Details
          </button>
        </div>

        <dl class="grid grid-cols-2 gap-x-4 gap-y-2 text-[13px]">
          <dt class="text-[var(--text-muted)]">MDM / Autopilot / DEP</dt>
          <dd
            class="mono-telemetry text-right font-medium"
            style={report.security.mdm_enrolled || report.security.autopilot_or_dep
              ? "color: var(--status-red);"
              : "color: var(--status-green);"}
          >
            {report.security.mdm_enrolled || report.security.autopilot_or_dep
              ? "Enrolled"
              : report.security.mdm_enrolled === false
                ? "Clear"
                : "Unverified"}
          </dd>

          <dt class="text-[var(--text-muted)]">Activation Lock</dt>
          <dd
            class="mono-telemetry text-right font-medium"
            style={report.security.activation_lock
              ? "color: var(--status-red);"
              : "color: var(--text-secondary);"}
          >
            {report.security.activation_lock === true
              ? "Locked"
              : report.security.activation_lock === false
                ? "Off"
                : "Unverified"}
          </dd>

          <dt class="text-[var(--text-muted)]">TPM &amp; Secure Boot</dt>
          <dd class="mono-telemetry text-right text-[var(--text-secondary)]">
            {report.security.tpm_present ? report.security.tpm_version ?? "Present" : "No TPM"}
            · {report.security.secure_boot === true
              ? "SB on"
              : report.security.secure_boot === false
                ? "SB off"
                : "SB unknown"}
          </dd>

          <dt class="text-[var(--text-muted)]">Disk encryption</dt>
          <dd class="mono-telemetry text-right text-[var(--text-secondary)]">
            {report.security.disk_encryption_enabled === true
              ? "Enabled"
              : report.security.disk_encryption_enabled === false
                ? "Off"
                : "Unverified"}
          </dd>
        </dl>
      </div>
    </section>
  </div>

  <!-- Band 2: Physical Memory PCB Map & Storage Bays -->
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <!-- Memory PCB Slot Schematic -->
    <section class="bench-plate flex flex-col gap-4 rounded-xl p-6">
      <div class="flex items-baseline justify-between gap-2">
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">Memory &amp; slot map</h2>
        <button
          type="button"
          onclick={() => onOpenDeepDive("memory")}
          class="cursor-pointer text-[12px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
        >
          Details
        </button>
      </div>

      <div class="flex flex-wrap items-baseline justify-between gap-2">
        <div class="mono-telemetry text-[28px] leading-none font-medium text-[var(--text-primary)]">
          {formatBytes(report.memory.total_bytes)}
          {#if report.memory.memory_type}
            <span class="text-[14px] font-normal text-[var(--text-secondary)]">
              {report.memory.memory_type}{report.memory.speed_mts
                ? `-${report.memory.speed_mts}`
                : ""}
            </span>
          {/if}
        </div>
        <span class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
          {#if report.memory.is_soldered_only}
            Soldered · 0 free slots
          {:else if report.memory.total_slots !== null && report.memory.occupied_slots !== null}
            {report.memory.occupied_slots}/{report.memory.total_slots} slots · {plural(
              report.memory.free_slots ?? Math.max(0, report.memory.total_slots - report.memory.occupied_slots),
              "free",
              "free",
            )}
          {:else if isFieldLocked("memory")}
            Slot map locked
          {:else}
            {report.memory.channel_mode ?? "Channel unknown"}
          {/if}
        </span>
      </div>

      {#if report.memory.slots.length > 0}
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          {#each report.memory.slots as slot (slot.locator)}
            {#if slot.populated}
              <!-- Rendered occupied SODIMM PCB strip -->
              <div
                class="flex flex-col justify-between gap-3 rounded-lg border px-3 pt-3 pb-1"
                style="background: var(--pcb-surface); border-color: var(--pcb-border);"
              >
                <div class="flex items-center justify-between gap-2">
                  <span class="mono-telemetry text-[12px] font-medium text-[var(--text-primary)]">
                    {slot.locator}
                  </span>
                  <span class="mono-telemetry text-[13px] font-medium text-[var(--text-primary)]">
                    {formatBytes(slot.capacity_bytes)}
                  </span>
                </div>

                <!-- DRAM IC dies -->
                <div class="grid grid-cols-4 gap-1" aria-hidden="true">
                  {#each [0, 1, 2, 3] as ic (ic)}
                    <div
                      class="h-3 rounded-[2px] border border-[var(--border-strong)] bg-[var(--bg-raised)]"
                    ></div>
                  {/each}
                </div>

                <p class="mono-telemetry truncate text-[11px] text-[var(--text-muted)]">
                  {slot.form_factor ?? "DIMM"}
                  {slot.manufacturer ? ` · ${slot.manufacturer}` : ""}
                </p>

                <!-- Gold edge connector pins with center notch -->
                <div class="flex items-center gap-[2px] pt-1" aria-hidden="true">
                  {#each Array(PIN_COUNT) as _, pinIdx (pinIdx)}
                    {#if pinIdx === 12}
                      <span class="w-1.5"></span>
                    {:else}
                      <span
                        class="h-1 flex-1 rounded-t-[1px]"
                        style="background: var(--pcb-pin); opacity: 0.7;"
                      ></span>
                    {/if}
                  {/each}
                </div>
              </div>
            {:else}
              <!-- Open upgrade slot -->
              <div
                class="flex flex-col justify-between gap-2 rounded-lg border border-dashed border-[var(--status-green-border)] bg-[var(--status-green-tint)] p-3"
              >
                <div class="flex items-center justify-between gap-2">
                  <span class="mono-telemetry text-[12px] font-medium text-[var(--text-primary)]">
                    {slot.locator}
                  </span>
                  <span class="mono-telemetry text-[12px]" style="color: var(--status-green);">
                    Empty
                  </span>
                </div>
                <p class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
                  Open {slot.form_factor ?? "SODIMM"} bay
                </p>
              </div>
            {/if}
          {/each}
        </div>
      {:else if report.memory.is_soldered_only}
        <div
          class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-4 py-3 text-[13px] text-[var(--text-secondary)]"
        >
          Memory is soldered on board ({report.memory.channel_mode ?? "Unified"}) and cannot be upgraded
        </div>
      {:else if isFieldLocked("memory")}
        <div
          class="flex items-center gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-4 py-3 text-[13px] text-[var(--text-muted)]"
        >
          <Lock size={16} strokeWidth={1.5} />
          <span>Per-slot SMBIOS DIMM map requires elevated scan</span>
        </div>
      {/if}

      {#if report.memory.max_capacity_bytes}
        <p class="mono-telemetry text-[12px] text-[var(--text-muted)]">
          Platform ceiling {formatBytes(report.memory.max_capacity_bytes)}
        </p>
      {/if}
    </section>

    <!-- Storage & Expansion Bays -->
    <section class="bench-plate flex flex-col gap-4 rounded-xl p-6">
      <div class="flex items-baseline justify-between gap-2">
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Storage &amp; expansion bays
        </h2>
        <button
          type="button"
          onclick={() => onOpenDeepDive("storage")}
          class="cursor-pointer text-[12px] text-[var(--text-muted)] hover:text-[var(--text-primary)]"
        >
          Details
        </button>
      </div>

      {#if report.storage.length === 0}
        <p class="text-[13px] text-[var(--text-secondary)]">No internal storage drives detected</p>
      {:else}
        <div class="flex flex-col divide-y divide-[var(--border-hairline)]">
          {#each report.storage as drive (drive.device_id)}
            {@const life = drive.smart?.remaining_life_percent}
            {@const lifeColor =
              life === null || life === undefined
                ? "var(--text-muted)"
                : life > 35
                  ? "var(--status-green)"
                  : life > 10
                    ? "var(--status-yellow)"
                    : "var(--status-red)"}
            <div class="flex flex-col gap-2 py-4 first:pt-0 last:pb-0">
              <div class="flex flex-wrap items-baseline justify-between gap-2">
                <span class="truncate text-[14px] font-medium text-[var(--text-primary)]">
                  {drive.model}
                </span>
                <span class="mono-telemetry text-[13px] text-[var(--text-secondary)]">
                  {formatStorageCapacity(drive.capacity_bytes)} · {drive.protocol.toUpperCase()}
                  {#if drive.pcie_gen}
                    Gen{drive.pcie_gen}
                  {/if}
                  {#if drive.pcie_lanes_current && drive.pcie_lanes_max}
                    x{drive.pcie_lanes_current}/{drive.pcie_lanes_max}
                  {/if}
                </span>
              </div>

              {#if life !== null && life !== undefined}
                <div class="flex items-center gap-3">
                  <div class="h-1.5 flex-1 overflow-hidden rounded bg-[var(--bg-raised)]">
                    <div
                      class="bar-fill h-full w-full rounded"
                      style="transform: scaleX({Math.max(0.02, Math.min(1, life / 100))}); background: {lifeColor};"
                    ></div>
                  </div>
                  <span class="mono-telemetry text-[12px] font-medium" style="color: {lifeColor};">
                    {life}% left
                  </span>
                </div>
              {/if}

              <div class="mono-telemetry flex flex-wrap gap-x-3 gap-y-1 text-[12px] text-[var(--text-muted)]">
                {#if drive.smart?.total_bytes_written !== null && drive.smart?.total_bytes_written !== undefined}
                  <span>{formatTbw(drive.smart.total_bytes_written)}</span>
                {/if}
                {#if drive.smart?.power_on_hours !== null && drive.smart?.power_on_hours !== undefined}
                  <span>{formatHours(drive.smart.power_on_hours)}</span>
                {/if}
                {#if drive.smart?.temperature_c !== null && drive.smart?.temperature_c !== undefined}
                  <span>{drive.smart.temperature_c}°C</span>
                {/if}
                {#if drive.is_soldered}
                  <span>Soldered</span>
                {/if}
                {#if isFieldLocked(`storage.${drive.device_id.replace("/dev/", "")}`)}
                  <span class="inline-flex items-center gap-1">
                    <Lock size={16} strokeWidth={1.5} />
                    <span>SMART wear locked</span>
                  </span>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/if}

      {#if freeStorageBays.length > 0}
        <div
          class="mt-auto flex items-center justify-between gap-2 rounded-lg border border-dashed border-[var(--status-green-border)] bg-[var(--status-green-tint)] px-3 py-2 text-[13px]"
        >
          <span class="font-medium text-[var(--text-primary)]">
            {plural(freeStorageBays.length, "open storage bay")}
          </span>
          <span class="mono-telemetry text-[12px] text-[var(--text-secondary)]">
            {freeStorageBays.map((b) => b.name).join(", ")}
          </span>
        </div>
      {/if}
    </section>
  </div>

  <!-- Band 3: Flat Ruled Platform Ledger (no card container) -->
  <section
    class="grid grid-cols-1 gap-6 border-y border-[var(--border-hairline)] py-6 sm:grid-cols-2 lg:grid-cols-4"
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
