<script lang="ts">
  import { Activity, HelpCircle, Layers, Search, SlidersHorizontal } from "lucide-svelte";
  import { formatStorageCapacity, formatBytes } from "../format";
  import type { ScanResult } from "../types";

  interface Props {
    activeTab: "overview" | "deep_dive" | "meetup_tests";
    onTabChange: (tab: "overview" | "deep_dive" | "meetup_tests") => void;
    onOpenSearch: () => void;
    onOpenSubsystem: (category: string) => void;
    onOpenShortcuts: () => void;
    scan: ScanResult | null;
  }

  let {
    activeTab,
    onTabChange,
    onOpenSearch,
    onOpenSubsystem,
    onOpenShortcuts,
    scan,
  }: Props = $props();

  const navItems: {
    id: "overview" | "deep_dive" | "meetup_tests";
    label: string;
    shortcut: string;
  }[] = [
    { id: "overview", label: "Overview", shortcut: "1" },
    { id: "deep_dive", label: "Deep dive", shortcut: "2" },
    { id: "meetup_tests", label: "Meetup tests", shortcut: "3" },
  ];

  interface SubsystemItem {
    category: string;
    label: string;
    color: string;
    value: string;
  }

  const subsystems = $derived.by<SubsystemItem[]>(() => {
    if (!scan) return [];
    const r = scan.report;

    // Battery
    const batPct = r.battery?.present ? r.battery.health_percent : null;
    const batColor = !r.battery
      ? "var(--text-muted)"
      : !r.battery.present
        ? "var(--status-yellow)"
        : batPct === null
          ? "var(--text-muted)"
          : batPct >= 80
            ? "var(--status-green)"
            : batPct >= 60
              ? "var(--status-yellow)"
              : "var(--status-red)";
    const batVal = !r.battery
      ? "AC only"
      : !r.battery.present
        ? "Missing"
        : batPct !== null
          ? `${batPct.toFixed(0)}%`
          : "Present";

    // Storage
    const badDrive = r.storage.some(
      (d) =>
        d.smart?.passed === false ||
        (d.smart?.media_errors ?? 0) > 0 ||
        (d.smart?.remaining_life_percent ?? 100) <= 10,
    );
    const warmOrWarnDrive = r.storage.some(
      (d) => (d.smart?.temperature_c ?? 0) >= 68 || (d.smart?.remaining_life_percent ?? 100) <= 35,
    );
    const d0 = r.storage[0];
    const storColor =
      r.storage.length === 0
        ? "var(--text-muted)"
        : badDrive
          ? "var(--status-red)"
          : warmOrWarnDrive
            ? "var(--status-yellow)"
            : "var(--status-green)";
    const storVal =
      r.storage.length === 0
        ? "None"
        : d0?.smart?.temperature_c !== null && d0?.smart?.temperature_c !== undefined
          ? `${d0.smart.temperature_c}°C`
          : formatStorageCapacity(d0.capacity_bytes);

    // Memory
    const tightSoldered =
      r.memory.is_soldered_only === true && r.memory.total_bytes <= 8 * 1024 * 1024 * 1024;
    const memColor = tightSoldered ? "var(--status-yellow)" : "var(--status-green)";
    const memVal = formatBytes(r.memory.total_bytes);

    // Graphics
    const gpuFault = r.gpus.some((g) => !g.healthy);
    const gpuColor =
      r.gpus.length === 0
        ? "var(--text-muted)"
        : gpuFault
          ? "var(--status-red)"
          : "var(--status-green)";
    const gpuVal = r.gpus.length === 0 ? "None" : gpuFault ? "Fault" : `${r.gpus.length} OK`;

    // Ownership
    const locked =
      r.security.mdm_enrolled === true ||
      r.security.autopilot_or_dep === true ||
      r.security.activation_lock === true;
    const secColor = locked
      ? "var(--status-red)"
      : r.security.mdm_enrolled === false
        ? "var(--status-green)"
        : "var(--text-muted)";
    const secVal = locked ? "Locked" : r.security.mdm_enrolled === false ? "Clear" : "Verify";

    return [
      { category: "battery", label: "Battery", color: batColor, value: batVal },
      { category: "storage", label: "Storage", color: storColor, value: storVal },
      { category: "memory", label: "Memory", color: memColor, value: memVal },
      { category: "gpu", label: "Graphics", color: gpuColor, value: gpuVal },
      { category: "security", label: "Ownership", color: secColor, value: secVal },
    ];
  });
</script>

<aside
  class="flex h-full w-[240px] shrink-0 flex-col border-r border-[var(--border-hairline)] bg-[var(--bg-rail)]"
>
  <!-- Quiet Brand Row -->
  <div class="flex h-14 items-center justify-between px-4">
    <div class="flex items-center gap-2.5">
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        width="22"
        height="22"
        fill="none"
        aria-hidden="true"
        class="shrink-0"
      >
        <rect
          x="1"
          y="1"
          width="22"
          height="22"
          rx="6"
          fill="var(--bg-surface)"
          stroke="var(--border-strong)"
          stroke-width="1"
        />
        <path d="M5 9V5H9" stroke="var(--text-muted)" stroke-width="1.5" />
        <path d="M15 5H19V9" stroke="var(--text-muted)" stroke-width="1.5" />
        <path d="M19 15V19H15" stroke="var(--text-muted)" stroke-width="1.5" />
        <path d="M9 19H5V15" stroke="var(--text-muted)" stroke-width="1.5" />
        <path
          d="M8.5 12.5L11 15L15.5 9.5"
          stroke="var(--status-green)"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
      <span class="text-[15px] font-medium text-[var(--text-primary)]">GoodAsNew</span>
    </div>

    <button
      type="button"
      onclick={onOpenShortcuts}
      aria-label="Keyboard shortcuts"
      title="Bench shortcuts (?)"
      class="pressable inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md text-[var(--text-muted)] hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)]"
    >
      <HelpCircle size={16} strokeWidth={1.5} />
    </button>
  </div>

  <!-- Search Trigger -->
  <div class="border-b border-[var(--border-hairline)] px-3 pt-1 pb-4">
    <button
      type="button"
      onclick={onOpenSearch}
      class="pressable flex h-9 w-full cursor-pointer items-center justify-between rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-[13px] text-[var(--text-muted)] hover:border-[var(--border-strong)] hover:text-[var(--text-secondary)]"
    >
      <span class="flex items-center gap-2">
        <Search size={16} strokeWidth={1.5} />
        <span>Search</span>
      </span>
      <kbd
        class="mono-telemetry inline-flex h-5 w-5 items-center justify-center rounded border border-[var(--border-hairline)] text-[11px] text-[var(--text-muted)]"
      >
        /
      </kbd>
    </button>
  </div>

  <!-- Inspect Navigation -->
  <nav
    aria-label="Inspection views"
    class="flex flex-col gap-1 border-b border-[var(--border-hairline)] px-3 py-4"
  >
    <span class="px-2 pb-2 text-[12px] text-[var(--text-muted)]">Inspect</span>
    {#each navItems as item (item.id)}
      {@const active = activeTab === item.id}
      <button
        type="button"
        onclick={() => onTabChange(item.id)}
        aria-current={active ? "page" : undefined}
        class="pressable flex h-9 w-full cursor-pointer items-center justify-between rounded-lg px-2 text-[14px] font-medium {active
          ? 'nav-active-pill'
          : 'border border-transparent text-[var(--text-secondary)] hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)]'}"
      >
        <span class="flex items-center gap-2">
          <span
            class="flex w-5 items-center justify-center {active
              ? 'text-[var(--text-primary)]'
              : 'text-[var(--text-muted)]'}"
          >
            {#if item.id === "overview"}
              <Activity size={16} strokeWidth={1.5} />
            {:else if item.id === "deep_dive"}
              <Layers size={16} strokeWidth={1.5} />
            {:else}
              <SlidersHorizontal size={16} strokeWidth={1.5} />
            {/if}
          </span>
          <span>{item.label}</span>
        </span>
        <kbd
          class="mono-telemetry inline-flex h-5 w-5 items-center justify-center rounded border border-[var(--border-hairline)] text-[11px] text-[var(--text-muted)]"
        >
          {item.shortcut}
        </kbd>
      </button>
    {/each}
  </nav>

  <!-- Live Subsystems Health Rail -->
  {#if subsystems.length > 0}
    <div class="flex flex-1 flex-col gap-1 overflow-y-auto px-3 py-4">
      <span class="px-2 pb-2 text-[12px] text-[var(--text-muted)]">Subsystems</span>
      {#each subsystems as item (item.category)}
        <button
          type="button"
          onclick={() => onOpenSubsystem(item.category)}
          class="pressable flex h-8 w-full cursor-pointer items-center justify-between rounded-lg px-2 text-[13px] text-[var(--text-secondary)] hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)]"
        >
          <span class="flex items-center gap-2">
            <span class="flex w-5 items-center justify-center">
              <span class="h-2 w-2 rounded-full" style="background: {item.color};"></span>
            </span>
            <span>{item.label}</span>
          </span>
          <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">{item.value}</span>
        </button>
      {/each}
    </div>
  {/if}

  <!-- Quiet Bench Status Footer -->
  <div
    class="mono-telemetry mt-auto flex items-center justify-between border-t border-[var(--border-hairline)] px-4 py-3 text-[12px] text-[var(--text-muted)]"
  >
    <span class="inline-flex items-center gap-2">
      <span class="h-1.5 w-1.5 rounded-full" style="background: var(--status-green);"></span>
      <span>Offline</span>
    </span>
    <span>v1.1</span>
  </div>
</aside>
