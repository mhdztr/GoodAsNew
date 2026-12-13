<script lang="ts">
  import { Check, Copy, HelpCircle, Lock, Search, X } from "lucide-svelte";
  import {
    HARDWARE_GLOSSARY,
    formatBool,
    formatBytes,
    formatHours,
    formatMwh,
    formatStorageCapacity,
    formatTbw,
    plural,
  } from "../format";
  import type { SystemReport } from "../types";

  interface Props {
    source: string;
    report: SystemReport;
    elevating: boolean;
    onRunElevatedScan: () => void;
    initialCategory?: string;
    searchInputEl?: HTMLInputElement | null;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let {
    source,
    report,
    elevating,
    onRunElevatedScan,
    initialCategory = "all",
    searchInputEl = $bindable(null),
    onNotify,
  }: Props = $props();

  interface DetailRow {
    id: string;
    category: string;
    categoryLabel: string;
    metric: string;
    value: string;
    glossaryKey?: string;
    locked?: boolean;
  }

  let selectedCategory = $state("all");
  let query = $state("");
  let copiedId = $state<string | null>(null);
  let openHintId = $state<string | null>(null);

  $effect(() => {
    if (initialCategory) {
      selectedCategory = initialCategory;
    }
  });

  const categories = [
    { id: "all", label: "All subsystems" },
    { id: "identity", label: "Identity & BIOS" },
    { id: "battery", label: "Battery & power" },
    { id: "storage", label: "Storage & SMART" },
    { id: "memory", label: "Memory & slots" },
    { id: "cpu", label: "CPU & thermals" },
    { id: "gpu", label: "Graphics" },
    { id: "display", label: "Display (EDID)" },
    { id: "network", label: "Connectivity" },
    { id: "security", label: "Security & locks" },
    { id: "locked", label: "Locked metrics" },
  ];

  const allRows = $derived.by<DetailRow[]>(() => {
    const rows: DetailRow[] = [];
    const add = (
      category: string,
      categoryLabel: string,
      metric: string,
      value: string | null | undefined,
      opts?: { glossaryKey?: string; locked?: boolean },
    ) => {
      rows.push({
        id: `${category}:${metric}:${rows.length}`,
        category,
        categoryLabel,
        metric,
        value: value && value.trim().length > 0 ? value : "Unavailable",
        glossaryKey: opts?.glossaryKey,
        locked: opts?.locked,
      });
    };

    // Identity & BIOS
    add("identity", "Identity & BIOS", "Manufacturer", report.identity.manufacturer);
    add("identity", "Identity & BIOS", "Model", report.identity.model);
    add("identity", "Identity & BIOS", "SKU", report.identity.sku);
    add("identity", "Identity & BIOS", "Board name", report.identity.board_name);
    add("identity", "Identity & BIOS", "Serial number", report.identity.serial_number);
    add("identity", "Identity & BIOS", "Hostname", report.identity.hostname);
    add("identity", "Identity & BIOS", "BIOS vendor", report.identity.bios_vendor);
    add("identity", "Identity & BIOS", "BIOS version", report.identity.bios_version);
    add("identity", "Identity & BIOS", "BIOS date", report.identity.bios_date);
    add(
      "identity",
      "Identity & BIOS",
      "Privilege tier",
      `${report.probe_meta.privilege_tier} (${report.probe_meta.os_name} ${report.probe_meta.architecture})`,
    );

    // Battery & Power
    if (report.battery) {
      add("battery", "Battery & power", "Battery present", formatBool(report.battery.present));
      add(
        "battery",
        "Battery & power",
        "Health",
        report.battery.health_percent !== null ? `${report.battery.health_percent.toFixed(1)}%` : null,
      );
      add(
        "battery",
        "Battery & power",
        "Cycle count",
        report.battery.cycle_count?.toString(),
      );
      add(
        "battery",
        "Battery & power",
        "Full charge capacity",
        formatMwh(report.battery.full_charge_capacity_mwh),
      );
      add(
        "battery",
        "Battery & power",
        "Design capacity",
        formatMwh(report.battery.design_capacity_mwh),
      );
      add("battery", "Battery & power", "Chemistry", report.battery.chemistry);
      add("battery", "Battery & power", "Manufacturer", report.battery.manufacturer);
      add("battery", "Battery & power", "Status", report.battery.status);
      add(
        "battery",
        "Battery & power",
        "Voltage",
        report.battery.voltage_mv ? `${(report.battery.voltage_mv / 1000).toFixed(2)} V` : null,
      );
      add(
        "battery",
        "Battery & power",
        "Live power draw",
        report.battery.power_draw_mw !== null
          ? `${(report.battery.power_draw_mw / 1000).toFixed(2)} W`
          : null,
      );
    } else {
      add("battery", "Battery & power", "Battery", "Not present (desktop or AC only)");
    }
    if (report.adapter) {
      add("battery", "Battery & power", "AC connected", formatBool(report.adapter.connected));
      add(
        "battery",
        "Battery & power",
        "Adapter wattage",
        report.adapter.wattage_w ? `${report.adapter.wattage_w} W` : null,
      );
      add(
        "battery",
        "Battery & power",
        "Expected wattage",
        report.adapter.expected_wattage_w ? `${report.adapter.expected_wattage_w} W` : null,
      );
    }

    // Storage & SMART
    report.storage.forEach((d, idx) => {
      const prefix = `Drive ${idx + 1} (${d.device_id})`;
      add("storage", "Storage & SMART", `${prefix} model`, d.model);
      add(
        "storage",
        "Storage & SMART",
        `${prefix} capacity & bus`,
        `${formatStorageCapacity(d.capacity_bytes)} · ${d.protocol.toUpperCase()}`,
      );
      add("storage", "Storage & SMART", `${prefix} serial`, d.serial_number);
      add("storage", "Storage & SMART", `${prefix} firmware`, d.firmware);
      if (d.pcie_gen || d.pcie_lanes_current) {
        add(
          "storage",
          "Storage & SMART",
          `${prefix} PCIe link`,
          `Gen${d.pcie_gen ?? "?"} x${d.pcie_lanes_current ?? "?"} (max x${d.pcie_lanes_max ?? "?"})`,
          { glossaryKey: "PCIe link" },
        );
      }
      if (d.smart) {
        add(
          "storage",
          "Storage & SMART",
          `${prefix} SMART status`,
          formatBool(d.smart.passed, "Passed", "Failed"),
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} remaining life`,
          d.smart.remaining_life_percent !== null ? `${d.smart.remaining_life_percent}%` : null,
          { glossaryKey: "Percentage used" },
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} available spare`,
          d.smart.available_spare_percent !== null ? `${d.smart.available_spare_percent}%` : null,
          { glossaryKey: "Available spare" },
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} total written`,
          formatTbw(d.smart.total_bytes_written),
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} power-on hours`,
          formatHours(d.smart.power_on_hours),
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} unsafe shutdowns`,
          d.smart.unsafe_shutdowns?.toString(),
          { glossaryKey: "Unsafe shutdowns" },
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} media errors`,
          d.smart.media_errors?.toString(),
          { glossaryKey: "Media errors" },
        );
        add(
          "storage",
          "Storage & SMART",
          `${prefix} temperature`,
          d.smart.temperature_c !== null ? `${d.smart.temperature_c} °C` : null,
        );
      }
    });
    report.expansion_slots.forEach((slot) => {
      add(
        "storage",
        "Storage & SMART",
        `Expansion: ${slot.name}`,
        `${slot.slot_type} · ${slot.available ? "Available" : "In use"}`,
      );
    });

    // Memory & Slots
    add("memory", "Memory & slots", "Total physical RAM", formatBytes(report.memory.total_bytes));
    add("memory", "Memory & slots", "Memory type", report.memory.memory_type);
    add(
      "memory",
      "Memory & slots",
      "Speed",
      report.memory.speed_mts ? `${report.memory.speed_mts} MT/s` : null,
    );
    add("memory", "Memory & slots", "Channel mode", report.memory.channel_mode);
    add(
      "memory",
      "Memory & slots",
      "Soldered only",
      formatBool(report.memory.is_soldered_only),
      { glossaryKey: "Row of chips" },
    );
    add(
      "memory",
      "Memory & slots",
      "Max supported RAM",
      formatBytes(report.memory.max_capacity_bytes),
    );
    report.memory.slots.forEach((slot) => {
      const desc = slot.populated
        ? `${formatBytes(slot.capacity_bytes)} ${slot.memory_type ?? ""} ${slot.speed_mts ?? ""} MT/s (${slot.form_factor ?? "DIMM"})`
        : `Empty (${slot.form_factor ?? "SODIMM"})`;
      add("memory", "Memory & slots", `Slot ${slot.locator}`, desc.trim(), {
        glossaryKey: slot.form_factor === "Row of chips" ? "Row of chips" : undefined,
      });
    });

    // CPU & Thermals
    add("cpu", "CPU & thermals", "Processor", report.cpu.model);
    add("cpu", "CPU & thermals", "Vendor", report.cpu.vendor);
    add(
      "cpu",
      "CPU & thermals",
      "Cores / Threads",
      report.cpu.physical_cores
        ? `${report.cpu.physical_cores}C / ${report.cpu.logical_threads ?? "?"}T`
        : null,
    );
    add(
      "cpu",
      "CPU & thermals",
      "Base / Boost clock",
      report.cpu.boost_clock_mhz
        ? `${report.cpu.base_clock_mhz ?? "?"} / ${report.cpu.boost_clock_mhz} MHz`
        : null,
    );
    add(
      "cpu",
      "CPU & thermals",
      "L3 cache",
      report.cpu.l3_cache_kb ? `${(report.cpu.l3_cache_kb / 1024).toFixed(1)} MB` : null,
    );
    add(
      "cpu",
      "CPU & thermals",
      "Virtualization (VT-x / AMD-V)",
      formatBool(report.cpu.virtualization_supported, "Supported", "Disabled"),
    );
    add(
      "cpu",
      "CPU & thermals",
      "CPU idle temp",
      report.thermals.cpu_temp_c !== null ? `${report.thermals.cpu_temp_c.toFixed(1)} °C` : null,
    );
    report.thermals.fans.forEach((f) => {
      add("cpu", "CPU & thermals", `Fan: ${f.label}`, `${f.rpm} RPM`);
    });

    // GPUs
    report.gpus.forEach((g, idx) => {
      add(
        "gpu",
        "Graphics",
        `GPU ${idx + 1} (${g.kind})`,
        `${g.name} · ${g.healthy ? "Healthy" : `Fault (Code ${g.error_code ?? "?"})`}`,
        { glossaryKey: !g.healthy ? "Code 43" : undefined },
      );
      add("gpu", "Graphics", `GPU ${idx + 1} driver`, g.driver_version);
      if (g.vram_bytes) {
        add("gpu", "Graphics", `GPU ${idx + 1} VRAM`, formatBytes(g.vram_bytes));
      }
      if (g.pcie_link) {
        add("gpu", "Graphics", `GPU ${idx + 1} PCIe link`, g.pcie_link);
      }
    });

    // Displays (EDID)
    report.displays.forEach((d, idx) => {
      add(
        "display",
        "Display (EDID)",
        `Display ${idx + 1} panel ID`,
        `${d.panel_model_id ?? d.name} (${d.is_internal ? "Internal" : "External"})`,
        { glossaryKey: "EDID panel ID" },
      );
      add("display", "Display (EDID)", `Display ${idx + 1} manufacturer`, d.manufacturer_code);
      add(
        "display",
        "Display (EDID)",
        `Display ${idx + 1} resolution`,
        d.resolution_px
          ? `${d.resolution_px[0]}x${d.resolution_px[1]}${
              d.refresh_hz ? ` @ ${d.refresh_hz.toFixed(1)} Hz` : ""
            }`
          : null,
      );
      add(
        "display",
        "Display (EDID)",
        `Display ${idx + 1} bit depth`,
        d.bit_depth ? `${d.bit_depth}-bit primary` : null,
        { glossaryKey: "Bit depth" },
      );
    });

    // Network
    add("network", "Connectivity", "Wi-Fi adapter", report.network.wifi_adapter);
    add("network", "Connectivity", "Wi-Fi standard", report.network.wifi_standard);
    add(
      "network",
      "Connectivity",
      "Wi-Fi signal (RSSI)",
      report.network.wifi_rssi_dbm !== null && report.network.wifi_rssi_dbm !== undefined
        ? `${report.network.wifi_rssi_dbm} dBm${report.network.wifi_link_speed_mbps ? ` · ${report.network.wifi_link_speed_mbps} Mbps` : ""}`
        : null,
    );
    add(
      "network",
      "Connectivity",
      "Bluetooth radio",
      report.network.bluetooth_healthy !== null && report.network.bluetooth_healthy !== undefined
        ? report.network.bluetooth_healthy
          ? "Healthy"
          : "Fault / disabled"
        : null,
    );
    add("network", "Connectivity", "Ethernet adapter", report.network.ethernet_adapter);
    add(
      "network",
      "Connectivity",
      "MAC addresses",
      report.network.mac_addresses.length > 0 ? report.network.mac_addresses.join(", ") : null,
    );

    // Security & Locks
    add(
      "security",
      "Security & locks",
      "MDM enrolled",
      formatBool(report.security.mdm_enrolled),
      { glossaryKey: "MDM / Autopilot / DEP" },
    );
    add(
      "security",
      "Security & locks",
      "Autopilot / Apple DEP",
      formatBool(report.security.autopilot_or_dep),
      { glossaryKey: "MDM / Autopilot / DEP" },
    );
    add(
      "security",
      "Security & locks",
      "Activation Lock",
      formatBool(report.security.activation_lock),
      { glossaryKey: "Activation Lock" },
    );
    add(
      "security",
      "Security & locks",
      "Computrace / Absolute",
      formatBool(report.security.computrace_active),
      { glossaryKey: "Computrace" },
    );
    add(
      "security",
      "Security & locks",
      "BIOS supervisor password",
      report.security.bios_password_set !== null && report.security.bios_password_set !== undefined
        ? `${report.security.bios_password_set ? "Locked" : "Clear"}${report.security.bios_lock_source ? ` (${report.security.bios_lock_source})` : ""}`
        : null,
    );
    add(
      "security",
      "Security & locks",
      "TPM",
      report.security.tpm_present
        ? report.security.tpm_version ?? "Present"
        : formatBool(report.security.tpm_present),
      { glossaryKey: "TPM 2.0" },
    );
    add(
      "security",
      "Security & locks",
      "Secure Boot",
      formatBool(report.security.secure_boot, "Enabled", "Disabled"),
      { glossaryKey: "Secure Boot" },
    );
    add(
      "security",
      "Security & locks",
      "Disk encryption",
      formatBool(report.security.disk_encryption_enabled, "Enabled", "Off"),
    );
    add(
      "security",
      "Security & locks",
      "OS license status",
      report.security.os_license_status?.replace(/_/g, " "),
    );

    // Locked metrics
    report.probe_meta.locked_metrics.forEach((lm) => {
      add("locked", "Locked metrics", lm.field_path, lm.reason, { locked: true });
    });

    return rows;
  });

  const filteredRows = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return allRows.filter((row) => {
      if (selectedCategory !== "all" && row.category !== selectedCategory) return false;
      if (!q) return true;
      return (
        row.metric.toLowerCase().includes(q) ||
        row.value.toLowerCase().includes(q) ||
        row.categoryLabel.toLowerCase().includes(q)
      );
    });
  });

  async function copyRow(row: DetailRow) {
    await navigator.clipboard?.writeText(`${row.metric}: ${row.value}`).catch(() => {});
    copiedId = row.id;
    onNotify(`Copied ${row.metric}`);
    setTimeout(() => {
      if (copiedId === row.id) copiedId = null;
    }, 1400);
  }
</script>

<div class="flex flex-col gap-6">
  <!-- Clean page header -->
  <header
    class="flex flex-wrap items-end justify-between gap-4 border-b border-[var(--border-hairline)] pb-6"
  >
    <div class="flex flex-col gap-1">
      <h1 class="text-[28px] leading-[1.15] font-medium tracking-[-0.02em] text-[var(--text-primary)]">
        Deep dive
      </h1>
      <p class="text-[14px] text-[var(--text-secondary)]">
        Full subsystem dossier for buyers, sellers, and repair verification
      </p>
    </div>

    <div class="flex items-center gap-3">
      <div class="relative w-64 sm:w-72">
        <Search
          size={16}
          strokeWidth={1.5}
          class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-[var(--text-muted)]"
        />
        <input
          bind:this={searchInputEl}
          type="text"
          bind:value={query}
          placeholder="Search metrics"
          class="h-9 w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] pr-10 pl-9 text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--border-strong)] focus:outline-none"
        />
        {#if query}
          <button
            type="button"
            onclick={() => (query = "")}
            aria-label="Clear search"
            class="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer text-[var(--text-muted)] hover:text-[var(--text-primary)]"
          >
            <X size={16} strokeWidth={1.5} />
          </button>
        {:else}
          <kbd
            class="mono-telemetry pointer-events-none absolute top-1/2 right-2 inline-flex h-5 w-5 -translate-y-1/2 items-center justify-center rounded border border-[var(--border-hairline)] text-[11px] text-[var(--text-muted)]"
          >
            /
          </kbd>
        {/if}
      </div>

      <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
        {plural(filteredRows.length, "row")}
      </span>

      {#if source === "live" && report.probe_meta.locked_metrics.length > 0}
        <button
          type="button"
          onclick={onRunElevatedScan}
          disabled={elevating}
          class="pressable inline-flex h-9 cursor-pointer items-center rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
        >
          {elevating ? "Authenticating" : "Run elevated scan"}
        </button>
      {/if}
    </div>
  </header>

  <div class="grid grid-cols-1 gap-8 lg:grid-cols-[200px_1fr]">
    <!-- Borderless Subsystem Rail -->
    <aside class="flex flex-row gap-1 overflow-x-auto lg:flex-col lg:self-start">
      {#each categories as cat (cat.id)}
        {@const count =
          cat.id === "all"
            ? allRows.length
            : allRows.filter((r) => r.category === cat.id).length}
        <button
          type="button"
          onclick={() => (selectedCategory = cat.id)}
          class="pressable flex h-9 shrink-0 cursor-pointer items-center justify-between gap-2 rounded-lg px-3 text-[13px] font-medium {selectedCategory ===
          cat.id
            ? 'nav-active-pill'
            : 'border border-transparent text-[var(--text-secondary)] hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)]'}"
        >
          <span class="truncate">{cat.label}</span>
          <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">{count}</span>
        </button>
      {/each}
    </aside>

    <!-- Full-height Data Ledger -->
    <section class="surface-lit min-w-0 overflow-hidden rounded-xl">
      {#if filteredRows.length === 0}
        <div class="p-8 text-center text-[14px] text-[var(--text-muted)]">
          No attributes match "{query}"
        </div>
      {:else}
        <div class="overflow-x-auto">
          <table class="w-full border-collapse text-left">
            <thead class="border-b border-[var(--border-hairline)] bg-[var(--bg-rail)] text-[12px] text-[var(--text-secondary)]">
              <tr>
                <th class="px-4 py-3 font-medium">Metric</th>
                <th class="px-4 py-3 font-medium">Value</th>
                <th class="w-20 px-4 py-3 text-right font-medium">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-[var(--border-hairline)]">
              {#each filteredRows as row (row.id)}
                {@const hintText = row.glossaryKey ? HARDWARE_GLOSSARY[row.glossaryKey] : null}
                <tr class="hover:bg-[var(--bg-raised)]/30">
                  <td class="px-4 py-3 align-top">
                    <div class="flex items-center gap-2">
                      {#if row.locked}
                        <Lock size={16} strokeWidth={1.5} class="shrink-0 text-[var(--text-muted)]" />
                      {/if}
                      <span class="text-[14px] font-medium text-[var(--text-primary)]">
                        {row.metric}
                      </span>
                    </div>
                    {#if selectedCategory === "all"}
                      <div class="mt-0.5 text-[12px] text-[var(--text-muted)]">
                        {row.categoryLabel}
                      </div>
                    {/if}
                    {#if openHintId === row.id && hintText}
                      <p
                        class="mt-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2 text-[13px] leading-[1.5] text-[var(--text-secondary)]"
                      >
                        {hintText}
                      </p>
                    {/if}
                  </td>

                  <td class="mono-telemetry px-4 py-3 align-top text-[13px] break-all text-[var(--text-secondary)]">
                    {row.value}
                  </td>

                  <td class="px-4 py-3 text-right align-top">
                    <div class="inline-flex items-center gap-1">
                      {#if hintText}
                        <button
                          type="button"
                          onclick={() => (openHintId = openHintId === row.id ? null : row.id)}
                          aria-label={`Explain ${row.metric}`}
                          title="What this means"
                          class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--bg-raised)] hover:text-[var(--text-primary)]"
                        >
                          <HelpCircle size={16} strokeWidth={1.5} />
                        </button>
                      {/if}
                      <button
                        type="button"
                        onclick={() => copyRow(row)}
                        aria-label={`Copy ${row.metric}`}
                        title="Copy row"
                        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--bg-raised)] hover:text-[var(--text-primary)]"
                      >
                        {#if copiedId === row.id}
                          <Check size={16} strokeWidth={1.5} style="color: var(--status-green);" />
                        {:else}
                          <Copy size={16} strokeWidth={1.5} />
                        {/if}
                      </button>
                    </div>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  </div>
</div>
