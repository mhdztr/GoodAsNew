<script lang="ts">
  import { Eye, EyeOff, Moon, RefreshCw, Sun } from "lucide-svelte";
  import type { FixtureMeta } from "../types";

  interface Props {
    activeTab: "overview" | "deep_dive" | "meetup_tests";
    onTabChange: (tab: "overview" | "deep_dive" | "meetup_tests") => void;
    source: string;
    fixtures: FixtureMeta[];
    onSourceChange: (source: string) => void;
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
    redact,
    onToggleRedact,
    theme,
    onToggleTheme,
    loading,
    onRescan,
  }: Props = $props();
</script>

<header
  class="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border-hairline)] pb-4"
>
  <div class="flex items-center gap-3">
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 32 32"
      width="32"
      height="32"
      fill="none"
      aria-hidden="true"
      class="shrink-0"
    >
      <rect
        x="1"
        y="1"
        width="30"
        height="30"
        rx="7"
        fill="var(--bg-surface)"
        stroke="var(--border-strong)"
        stroke-width="1"
      />
      <path d="M7 11V7H11" stroke="var(--text-secondary)" stroke-width="1.5" />
      <path d="M21 7H25V11" stroke="var(--text-secondary)" stroke-width="1.5" />
      <path d="M25 21V25H21" stroke="var(--text-secondary)" stroke-width="1.5" />
      <path d="M11 25H7V21" stroke="var(--text-secondary)" stroke-width="1.5" />
      <path
        d="M11.5 16.5L14.5 19.5L21 13"
        stroke="var(--status-green)"
        stroke-width="2.2"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </svg>
    <div class="min-w-0">
      <h1 class="text-sm font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
        GoodAsNew
      </h1>
      <p class="truncate text-xs text-[var(--text-muted)]">
        Hardware condition &amp; dealbreaker inspector
      </p>
    </div>
  </div>

  <nav
    aria-label="Inspection view"
    class="inline-flex items-center gap-1 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-1"
  >
    <button
      type="button"
      onclick={() => onTabChange("overview")}
      aria-current={activeTab === "overview" ? "page" : undefined}
      class="pressable inline-flex h-7 cursor-pointer items-center gap-2 rounded-md px-3 text-xs font-medium {activeTab ===
      'overview'
        ? 'bg-[var(--bg-elevated)] text-[var(--text-primary)]'
        : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      <span>Overview</span>
      <kbd
        class="mono-telemetry hidden rounded border border-[var(--border-hairline)] px-1 text-[10px] text-[var(--text-muted)] sm:inline"
        >1</kbd
      >
    </button>
    <button
      type="button"
      onclick={() => onTabChange("deep_dive")}
      aria-current={activeTab === "deep_dive" ? "page" : undefined}
      class="pressable inline-flex h-7 cursor-pointer items-center gap-2 rounded-md px-3 text-xs font-medium {activeTab ===
      'deep_dive'
        ? 'bg-[var(--bg-elevated)] text-[var(--text-primary)]'
        : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      <span>Deep dive</span>
      <kbd
        class="mono-telemetry hidden rounded border border-[var(--border-hairline)] px-1 text-[10px] text-[var(--text-muted)] sm:inline"
        >2</kbd
      >
    </button>
    <button
      type="button"
      onclick={() => onTabChange("meetup_tests")}
      aria-current={activeTab === "meetup_tests" ? "page" : undefined}
      class="pressable inline-flex h-7 cursor-pointer items-center gap-2 rounded-md px-3 text-xs font-medium {activeTab ===
      'meetup_tests'
        ? 'bg-[var(--bg-elevated)] text-[var(--text-primary)]'
        : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]'}"
    >
      <span>Meetup tests</span>
      <kbd
        class="mono-telemetry hidden rounded border border-[var(--border-hairline)] px-1 text-[10px] text-[var(--text-muted)] sm:inline"
        >3</kbd
      >
    </button>
  </nav>

  <div class="flex flex-wrap items-center gap-2">
    <label class="sr-only" for="source-select">Inspection source</label>
    <select
      id="source-select"
      value={source}
      onchange={(e) => onSourceChange(e.currentTarget.value)}
      class="h-8 max-w-[200px] cursor-pointer rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2.5 text-xs text-[var(--text-primary)] hover:border-[var(--border-strong)]"
    >
      <option value="live">Live machine</option>
      <optgroup label="Sample laptops (Demo)">
        {#each fixtures as fx (fx.id)}
          <option value={fx.id}>{fx.label}</option>
        {/each}
      </optgroup>
    </select>

    <button
      type="button"
      onclick={onToggleRedact}
      title={redact ? "Serials and MACs are masked" : "Serials and MACs are exposed"}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 text-xs font-medium {redact
        ? 'border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]'
        : 'border-[var(--status-yellow-border)] bg-[var(--status-yellow-tint)] text-[var(--status-yellow)]'}"
    >
      {#if redact}
        <EyeOff size={14} strokeWidth={1.5} />
        <span>Privacy on</span>
      {:else}
        <Eye size={14} strokeWidth={1.5} />
        <span>Unredacted</span>
      {/if}
    </button>

    <button
      type="button"
      onclick={onToggleTheme}
      aria-label={theme === "dark" ? "Switch to light lab sheet theme" : "Switch to dark bench theme"}
      title={theme === "dark" ? "Light lab sheet" : "Dark bench"}
      class="pressable inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
    >
      {#if theme === "dark"}
        <Sun size={15} strokeWidth={1.5} />
      {:else}
        <Moon size={15} strokeWidth={1.5} />
      {/if}
    </button>

    <button
      type="button"
      onclick={onRescan}
      disabled={loading}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-xs font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
    >
      <RefreshCw size={14} strokeWidth={1.5} />
      <span>{loading ? "Scanning" : "Rescan"}</span>
    </button>
  </div>
</header>

