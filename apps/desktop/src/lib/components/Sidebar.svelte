<script lang="ts">
  import {
    Activity,
    Eye,
    EyeOff,
    Layers,
    Moon,
    RefreshCw,
    SlidersHorizontal,
    Sun,
  } from "lucide-svelte";
  import { formatIdentityTitle } from "../format";
  import type { FixtureMeta, ScanResult } from "../types";

  interface Props {
    activeTab: "overview" | "deep_dive" | "meetup_tests";
    onTabChange: (tab: "overview" | "deep_dive" | "meetup_tests") => void;
    source: string;
    fixtures: FixtureMeta[];
    onSourceChange: (source: string) => void;
    scan: ScanResult | null;
    redact: boolean;
    onToggleRedact: () => void;
    theme: "dark" | "light";
    onToggleTheme: () => void;
    loading: boolean;
    onRescan: () => void;
  }

  let {
    activeTab,
    onTabChange,
    source,
    fixtures,
    onSourceChange,
    scan,
    redact,
    onToggleRedact,
    theme,
    onToggleTheme,
    loading,
    onRescan,
  }: Props = $props();

  const statusColor = $derived.by(() => {
    if (!scan) return "var(--text-muted)";
    if (scan.verdict.zone === "green") return "var(--status-green)";
    if (scan.verdict.zone === "yellow") return "var(--status-yellow)";
    return "var(--status-red)";
  });

  const navItems: {
    id: "overview" | "deep_dive" | "meetup_tests";
    label: string;
    shortcut: string;
  }[] = [
    { id: "overview", label: "Overview", shortcut: "1" },
    { id: "deep_dive", label: "Deep dive", shortcut: "2" },
    { id: "meetup_tests", label: "Meetup tests", shortcut: "3" },
  ];
</script>

<aside
  class="flex h-full w-[248px] shrink-0 flex-col border-r border-[var(--border-hairline)] bg-[var(--bg-rail)]"
>
  <!-- Brand mark -->
  <div class="flex h-14 items-center justify-between border-b border-[var(--border-hairline)] px-4">
    <div class="flex items-center gap-3">
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        width="24"
        height="24"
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
    <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">v1.0</span>
  </div>

  <!-- Target machine selector -->
  <div class="flex flex-col gap-2 border-b border-[var(--border-hairline)] px-4 py-4">
    <label for="machine-select" class="text-[12px] text-[var(--text-muted)]">Target machine</label>
    <select
      id="machine-select"
      value={source}
      onchange={(e) => onSourceChange(e.currentTarget.value)}
      class="h-9 w-full cursor-pointer rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3 text-[13px] text-[var(--text-primary)] hover:border-[var(--border-strong)]"
    >
      <option value="live">Live machine</option>
      <optgroup label="Sample laptops">
        {#each fixtures as fx (fx.id)}
          <option value={fx.id}>{fx.label}</option>
        {/each}
      </optgroup>
    </select>
    {#if scan}
      <p class="mono-telemetry truncate text-[12px] text-[var(--text-muted)]">
        {formatIdentityTitle(scan.report.identity)}
      </p>
    {/if}
  </div>

  <!-- Navigation -->
  <nav aria-label="Inspection views" class="flex flex-col gap-1 px-3 py-4">
    <span class="px-2 pb-2 text-[12px] text-[var(--text-muted)]">Inspect</span>
    {#each navItems as item (item.id)}
      {@const active = activeTab === item.id}
      <button
        type="button"
        onclick={() => onTabChange(item.id)}
        aria-current={active ? "page" : undefined}
        class="pressable flex h-9 w-full cursor-pointer items-center justify-between rounded-lg px-2 text-[14px] font-medium {active
          ? 'bench-active'
          : 'text-[var(--text-secondary)] hover:bg-[var(--bg-surface)] hover:text-[var(--text-primary)]'}"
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

  <!-- Live verdict badge on secondary tabs -->
  {#if scan && activeTab !== "overview"}
    <div class="px-3">
      <button
        type="button"
        onclick={() => onTabChange("overview")}
        class="pressable flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3 py-3 text-left hover:border-[var(--border-strong)]"
      >
        <div class="flex min-w-0 items-center gap-2">
          <span
            class="h-2 w-2 shrink-0 rounded-full"
            style="background: {statusColor};"
          ></span>
          <span class="truncate text-[13px] font-medium text-[var(--text-primary)]">
            {scan.verdict.headline}
          </span>
        </div>
        <span class="mono-telemetry shrink-0 text-[12px] text-[var(--text-secondary)]">
          {scan.verdict.score}/100
        </span>
      </button>
    </div>
  {/if}

  <!-- Bench controls -->
  <div class="mt-auto flex flex-col gap-2 border-t border-[var(--border-hairline)] px-3 py-4">
    <button
      type="button"
      onclick={onToggleRedact}
      class="pressable flex h-9 w-full cursor-pointer items-center justify-between rounded-lg border px-3 text-[13px] font-medium {redact
        ? 'border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]'
        : 'border-[var(--status-yellow-border)] bg-[var(--status-yellow-tint)] text-[var(--status-yellow)]'}"
    >
      <span class="flex items-center gap-2">
        <span class="flex w-5 items-center justify-center">
          {#if redact}
            <EyeOff size={16} strokeWidth={1.5} />
          {:else}
            <Eye size={16} strokeWidth={1.5} />
          {/if}
        </span>
        <span>Privacy shield</span>
      </span>
      <span class="mono-telemetry text-[12px]">{redact ? "On" : "Off"}</span>
    </button>

    <button
      type="button"
      onclick={onToggleTheme}
      class="pressable flex h-9 w-full cursor-pointer items-center justify-between rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3 text-[13px] font-medium text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
    >
      <span class="flex items-center gap-2">
        <span class="flex w-5 items-center justify-center">
          {#if theme === "dark"}
            <Sun size={16} strokeWidth={1.5} />
          {:else}
            <Moon size={16} strokeWidth={1.5} />
          {/if}
        </span>
        <span>{theme === "dark" ? "Lab sheet" : "Dark bench"}</span>
      </span>
    </button>

    <button
      type="button"
      onclick={onRescan}
      disabled={loading}
      class="pressable flex h-9 w-full cursor-pointer items-center justify-between rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
    >
      <span class="flex items-center gap-2">
        <span class="flex w-5 items-center justify-center">
          <RefreshCw size={16} strokeWidth={1.5} />
        </span>
        <span>{loading ? "Scanning" : "Rescan hardware"}</span>
      </span>
      <kbd class="mono-telemetry text-[11px] opacity-60">R</kbd>
    </button>

    <p class="mono-telemetry px-1 pt-1 text-[12px] text-[var(--text-muted)]">
      Offline · Zero telemetry
    </p>
  </div>
</aside>
