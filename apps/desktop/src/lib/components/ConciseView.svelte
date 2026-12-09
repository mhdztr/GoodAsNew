<script lang="ts">
  import {
    AlertTriangle,
    Battery,
    BatteryCharging,
    CheckCircle2,
    Cpu,
    HardDrive,
    Info,
    Lock,
    MemoryStick,
    Monitor,
    ShieldAlert,
    ShieldCheck,
    Wifi,
  } from "lucide-svelte";
  import {
    formatBytes,
    formatFixability,
    formatHours,
    formatMwh,
    formatStorageCapacity,
    formatTbw,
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

  const freeStorageBays = $derived(
    report.expansion_slots.filter(
      (s) => s.available && (s.slot_type === "m2_nvme" || s.slot_type === "sata_25"),
    ),
  );
</script>

<div class="flex flex-col gap-5">
  <!-- Row 1: Asymmetric 2:1 (Findings & Leverage | Battery + Security) -->
  <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
    <section
      class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5 lg:col-span-2"
    >
      <div class="flex items-center justify-between gap-2">
        <h3 class="text-sm font-semibold text-[var(--text-primary)]">
          Findings &amp; negotiation notes
        </h3>
        <span class="mono-telemetry text-xs text-[var(--text-muted)]">
          {verdict.findings.length} checkpoint(s)
        </span>
      </div>

      {#if verdict.findings.length === 0}
        <p class="text-sm text-[var(--text-secondary)]">No findings recorded for this scan.</p>
      {:else}
        <ul class="divide-y divide-[var(--border-hairline)]">
          {#each verdict.findings as finding (finding.id + finding.title)}
            {@const fixLabel = formatFixability(finding.fixability)}
            <li class="flex items-start gap-3 py-3 first:pt-1 last:pb-0">
              <div class="mt-0.5 flex w-5 shrink-0 justify-center">
                {#if finding.severity === "critical"}
                  <ShieldAlert size={16} strokeWidth={1.5} style="color: {severityColor(finding.severity)};" />
                {:else if finding.severity === "warning"}
                  <AlertTriangle size={16} strokeWidth={1.5} style="color: {severityColor(finding.severity)};" />
                {:else if finding.severity === "positive"}
                  <CheckCircle2 size={16} strokeWidth={1.5} style="color: {severityColor(finding.severity)};" />
                {:else}
                  <Info size={16} strokeWidth={1.5} style="color: {severityColor(finding.severity)};" />
                {/if}
              </div>

              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-2">
                  <span class="text-sm font-medium text-[var(--text-primary)]">
                    {finding.title}
                  </span>
                  {#if fixLabel}
                    <span
                      class="mono-telemetry rounded border border-[var(--border-hairline)] bg-[var(--bg-elevated)] px-1.5 py-0.5 text-[11px] text-[var(--text-secondary)]"
                    >
                      {fixLabel}
                    </span>
                  {/if}
                </div>
                <p class="mt-0.5 text-xs leading-relaxed text-[var(--text-secondary)]">
                  {finding.detail}
                </p>
                {#if finding.leverage_note}
                  <p class="mt-1 text-xs font-medium text-[var(--text-primary)]">
                    {finding.leverage_note}
                  </p>
                {/if}
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <div class="flex flex-col gap-4">
      <!-- Battery & Power Card -->
      <section
        class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
      >
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2 text-[var(--text-secondary)]">
            {#if report.battery?.status === "charging"}
              <BatteryCharging size={16} strokeWidth={1.5} />
            {:else}
              <Battery size={16} strokeWidth={1.5} />
            {/if}
            <h3 class="text-sm font-semibold text-[var(--text-primary)]">Battery &amp; power</h3>
          </div>
          <button
            type="button"
            onclick={() => onOpenDeepDive("battery")}
            class="cursor-pointer text-xs text-[var(--text-muted)] hover:text-[var(--text-primary)]"
          >
            Details
          </button>
        </div>

        {#if !report.battery}
          <p class="text-xs text-[var(--text-secondary)]">
            No internal battery reported (AC-powered / desktop chassis).
          </p>
        {:else if !report.battery.present}
          <p class="text-sm font-medium" style="color: var(--status-yellow);">
            Battery missing or disconnected
          </p>
          <p class="text-xs text-[var(--text-secondary)]">
            Check the internal battery connector and charging rail.
          </p>
        {:else}
          <div class="flex items-baseline justify-between gap-2">
            <span class="mono-telemetry text-2xl font-semibold text-[var(--text-primary)]">
              {batteryPct !== null ? `${batteryPct.toFixed(1)}%` : "Unknown"}
            </span>
            <span class="mono-telemetry text-xs text-[var(--text-secondary)]">
              {report.battery.cycle_count !== null
                ? `${report.battery.cycle_count} cycles`
                : "Cycles unverified"}
            </span>
          </div>

          {#if batteryPct !== null}
            <div class="h-2 w-full overflow-hidden rounded bg-[var(--bg-elevated)]">
              <div
                class="bar-fill h-full rounded"
                style="width: {batteryPct}%; background: {batteryColor};"
              ></div>
            </div>
          {/if}

          <dl class="grid grid-cols-2 gap-x-3 gap-y-1.5 pt-1 text-xs">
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
                  {report.adapter.wattage_w ? `${report.adapter.wattage_w}W connected` : "Connected"}
                  {#if report.adapter.expected_wattage_w}
                    / {report.adapter.expected_wattage_w}W
                  {/if}
                {:else}
                  Unplugged
                {/if}
              </dd>
            {/if}
          </dl>
        {/if}
      </section>

      <!-- Ownership & Security Card -->
      <section
        class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
      >
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2 text-[var(--text-secondary)]">
            <ShieldCheck size={16} strokeWidth={1.5} />
            <h3 class="text-sm font-semibold text-[var(--text-primary)]">Ownership &amp; locks</h3>
          </div>
          <button
            type="button"
            onclick={() => onOpenDeepDive("security")}
            class="cursor-pointer text-xs text-[var(--text-muted)] hover:text-[var(--text-primary)]"
          >
            Details
          </button>
        </div>

        <dl class="grid grid-cols-2 gap-x-3 gap-y-2 text-xs">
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
                : "SB ?"}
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
      </section>
    </div>
  </div>

  <!-- Row 2: Hero Moment #2 — Memory & Storage Slot Map -->
  <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
    <!-- Memory & Slot Map -->
    <section
      class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
    >
      <div class="flex items-center justify-between gap-2">
        <div class="flex items-center gap-2 text-[var(--text-secondary)]">
          <MemoryStick size={16} strokeWidth={1.5} />
          <h3 class="text-sm font-semibold text-[var(--text-primary)]">Memory &amp; slot map</h3>
        </div>
        <button
          type="button"
          onclick={() => onOpenDeepDive("memory")}
          class="cursor-pointer text-xs text-[var(--text-muted)] hover:text-[var(--text-primary)]"
        >
          Details
        </button>
      </div>

      <div class="flex flex-wrap items-baseline justify-between gap-2">
        <div class="mono-telemetry text-xl font-semibold text-[var(--text-primary)]">
          {formatBytes(report.memory.total_bytes)}
          {#if report.memory.memory_type}
            <span class="text-sm font-normal text-[var(--text-secondary)]">
              {report.memory.memory_type}{report.memory.speed_mts
                ? `-${report.memory.speed_mts}`
                : ""}
            </span>
          {/if}
        </div>
        <span class="mono-telemetry text-xs text-[var(--text-secondary)]">
          {#if report.memory.is_soldered_only}
            Soldered · 0 free slots
          {:else if report.memory.total_slots !== null && report.memory.occupied_slots !== null}
            {report.memory.occupied_slots}/{report.memory.total_slots} slots used ({report.memory
              .free_slots ?? Math.max(0, report.memory.total_slots - report.memory.occupied_slots)} free)
          {:else if isFieldLocked("memory")}
            Slot map locked (elevate)
          {:else}
            {report.memory.channel_mode ?? "Channel unknown"}
          {/if}
        </span>
      </div>

      {#if report.memory.slots.length > 0}
        <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
          {#each report.memory.slots as slot (slot.locator)}
            <div
              class="flex flex-col gap-1 rounded-lg border px-3 py-2.5 {slot.populated
                ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)]'
                : 'border-dashed border-[var(--status-green-border)] bg-[var(--status-green-tint)]'}"
            >
              <div class="flex items-center justify-between gap-2">
                <span class="mono-telemetry text-xs font-medium text-[var(--text-primary)]">
                  {slot.locator}
                </span>
                <span class="mono-telemetry text-xs text-[var(--text-secondary)]">
                  {slot.populated ? formatBytes(slot.capacity_bytes) : "Empty"}
                </span>
              </div>
              <p class="mono-telemetry truncate text-[11px] text-[var(--text-muted)]">
                {#if slot.populated}
                  {slot.form_factor ?? "DIMM"}
                  {slot.manufacturer ? ` · ${slot.manufacturer}` : ""}
                  {slot.part_number ? ` · ${slot.part_number}` : ""}
                {:else}
                  Open {slot.form_factor ?? "SODIMM"} upgrade slot
                {/if}
              </p>
            </div>
          {/each}
        </div>
      {:else if report.memory.is_soldered_only}
        <div
          class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2.5 text-xs text-[var(--text-secondary)]"
        >
          Memory is soldered on board ({report.memory.channel_mode ?? "Unified"}); capacity cannot be
          expanded later.
        </div>
      {:else if isFieldLocked("memory")}
        <div
          class="flex items-center gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2.5 text-xs text-[var(--text-muted)]"
        >
          <Lock size={14} strokeWidth={1.5} />
          <span>Per-slot SMBIOS DIMM breakdown requires elevated scan.</span>
        </div>
      {/if}

      {#if report.memory.max_capacity_bytes}
        <p class="mono-telemetry text-xs text-[var(--text-muted)]">
          Platform max supported: {formatBytes(report.memory.max_capacity_bytes)}
        </p>
      {/if}
    </section>

    <!-- Storage & Expansion Bays -->
    <section
      class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
    >
      <div class="flex items-center justify-between gap-2">
        <div class="flex items-center gap-2 text-[var(--text-secondary)]">
          <HardDrive size={16} strokeWidth={1.5} />
          <h3 class="text-sm font-semibold text-[var(--text-primary)]">
            Storage &amp; expansion bays
          </h3>
        </div>
        <button
          type="button"
          onclick={() => onOpenDeepDive("storage")}
          class="cursor-pointer text-xs text-[var(--text-muted)] hover:text-[var(--text-primary)]"
        >
          Details
        </button>
      </div>

      {#if report.storage.length === 0}
        <p class="text-xs text-[var(--text-secondary)]">No internal storage drives detected.</p>
      {:else}
        <div class="flex flex-col gap-2.5">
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
            <div
              class="flex flex-col gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 py-3"
            >
              <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="truncate text-xs font-medium text-[var(--text-primary)]">
                  {drive.model}
                </span>
                <span class="mono-telemetry text-xs text-[var(--text-secondary)]">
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
                  <div class="h-1.5 flex-1 overflow-hidden rounded bg-[var(--bg-elevated)]">
                    <div
                      class="bar-fill h-full rounded"
                      style="width: {Math.max(2, Math.min(100, life))}%; background: {lifeColor};"
                    ></div>
                  </div>
                  <span class="mono-telemetry text-xs font-medium" style="color: {lifeColor};">
                    {life}% life left
                  </span>
                </div>
              {/if}

              <div class="mono-telemetry flex flex-wrap gap-x-3 gap-y-1 text-[11px] text-[var(--text-muted)]">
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
                    <Lock size={11} strokeWidth={1.5} />
                    SMART wear locked (elevate)
                  </span>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/if}

      {#if freeStorageBays.length > 0}
        <div
          class="flex items-center justify-between rounded-lg border border-dashed border-[var(--status-green-border)] bg-[var(--status-green-tint)] px-3 py-2 text-xs"
        >
          <span class="font-medium text-[var(--text-primary)]">
            {freeStorageBays.length} open storage slot(s)
          </span>
          <span class="mono-telemetry text-[var(--text-secondary)]">
            {freeStorageBays.map((b) => b.name).join(", ")}
          </span>
        </div>
      {/if}
    </section>
  </div>

  <!-- Row 3: Compact 4-Column Platform Summary Strip -->
  <section
    class="grid grid-cols-1 divide-y divide-[var(--border-hairline)] rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] sm:grid-cols-2 sm:divide-x sm:divide-y-0 lg:grid-cols-4"
  >
    <div class="flex flex-col gap-1 p-4">
      <div class="flex items-center gap-2 text-xs text-[var(--text-muted)]">
        <Cpu size={14} strokeWidth={1.5} />
        <span>Processor &amp; thermals</span>
      </div>
      <p class="truncate text-xs font-medium text-[var(--text-primary)]">
        {report.cpu.model ?? "Unknown CPU"}
      </p>
      <p class="mono-telemetry text-[11px] text-[var(--text-secondary)]">
        {report.cpu.physical_cores ?? "?"}C / {report.cpu.logical_threads ?? "?"}T
        {#if report.thermals.cpu_temp_c !== null}
          · {report.thermals.cpu_temp_c.toFixed(0)}°C idle
        {/if}
      </p>
    </div>

    <div class="flex flex-col gap-1 p-4">
      <div class="flex items-center gap-2 text-xs text-[var(--text-muted)]">
        <Monitor size={14} strokeWidth={1.5} />
        <span>Graphics</span>
      </div>
      {#if report.gpus.length === 0}
        <p class="text-xs text-[var(--text-secondary)]">None detected</p>
      {:else}
        <p class="truncate text-xs font-medium text-[var(--text-primary)]">
          {report.gpus.map((g) => g.name).join(" + ")}
        </p>
        <p
          class="mono-telemetry text-[11px]"
          style={report.gpus.some((g) => !g.healthy)
            ? "color: var(--status-red);"
            : "color: var(--text-secondary);"}
        >
          {report.gpus.some((g) => !g.healthy)
            ? `Fault detected (Code ${report.gpus.find((g) => !g.healthy)?.error_code ?? "?"})`
            : `${report.gpus.length} GPU(s) healthy`}
        </p>
      {/if}
    </div>

    <div class="flex flex-col gap-1 p-4">
      <div class="flex items-center gap-2 text-xs text-[var(--text-muted)]">
        <Monitor size={14} strokeWidth={1.5} />
        <span>Display (EDID)</span>
      </div>
      {#if report.displays.length === 0}
        <p class="text-xs text-[var(--text-secondary)]">None detected</p>
      {:else}
        {@const primary = report.displays.find((d) => d.is_internal) ?? report.displays[0]}
        <p class="mono-telemetry truncate text-xs font-medium text-[var(--text-primary)]">
          {primary.panel_model_id ?? primary.name}
        </p>
        <p class="mono-telemetry text-[11px] text-[var(--text-secondary)]">
          {primary.resolution_px
            ? `${primary.resolution_px[0]}x${primary.resolution_px[1]}`
            : "Res ?"}
          {primary.refresh_hz ? ` @${primary.refresh_hz.toFixed(0)}Hz` : ""}
          {primary.bit_depth ? ` · ${primary.bit_depth}-bit` : ""}
        </p>
      {/if}
    </div>

    <div class="flex flex-col gap-1 p-4">
      <div class="flex items-center gap-2 text-xs text-[var(--text-muted)]">
        <Wifi size={14} strokeWidth={1.5} />
        <span>Connectivity</span>
      </div>
      <p class="truncate text-xs font-medium text-[var(--text-primary)]">
        {report.network.wifi_adapter ?? report.network.ethernet_adapter ?? "No NIC detected"}
      </p>
      <p class="mono-telemetry text-[11px] text-[var(--text-secondary)]">
        {report.network.wifi_standard ?? "Wi-Fi standard unverified"}
        {report.network.mac_addresses.length > 0
          ? ` · ${report.network.mac_addresses[0]}`
          : ""}
      </p>
    </div>
  </section>
</div>

