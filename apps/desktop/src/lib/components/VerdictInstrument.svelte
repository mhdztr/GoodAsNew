<script lang="ts">
  import { untrack } from "svelte";
  import { ChevronDown, Copy, Download, Image, Lock } from "lucide-svelte";
  import { exportReportText, getElevateCommand } from "../api";
  import { downloadTextFile, formatIdentityTitle, plural } from "../format";
  import type { SystemReport, Verdict } from "../types";

  interface Props {
    source: string;
    report: SystemReport;
    verdict: Verdict;
    redact: boolean;
    elevating: boolean;
    onRunElevatedScan: () => void;
    onOpenListingCard: () => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let {
    source,
    report,
    verdict,
    redact,
    elevating,
    onRunElevatedScan,
    onOpenListingCard,
    onNotify,
  }: Props = $props();

  let exportOpen = $state(false);
  let showElevateHelp = $state(false);
  let elevateCommand = $state("sudo -E goodasnew --full");

  let displayedScore = $state(0);
  let prevScore = 0;

  $effect(() => {
    const target = Math.max(0, Math.min(100, verdict.score));
    const startVal = untrack(() => prevScore);
    prevScore = target;

    if (
      typeof window === "undefined" ||
      window.matchMedia("(prefers-reduced-motion: reduce)").matches ||
      startVal === target
    ) {
      displayedScore = target;
      return;
    }

    let rafId = 0;
    const duration = 380;
    const started = performance.now();

    const step = (now: number) => {
      const t = Math.min(1, (now - started) / duration);
      // Ease-out-quart
      const eased = 1 - Math.pow(1 - t, 4);
      displayedScore = Math.round(startVal + (target - startVal) * eased);
      if (t < 1) {
        rafId = requestAnimationFrame(step);
      }
    };

    rafId = requestAnimationFrame(step);
    return () => cancelAnimationFrame(rafId);
  });

  const modelTitle = $derived(formatIdentityTitle(report.identity));
  const criticalCount = $derived(
    verdict.findings.filter((f) => f.severity === "critical").length,
  );
  const warningCount = $derived(
    verdict.findings.filter((f) => f.severity === "warning").length,
  );

  const statusColor = $derived.by(() => {
    if (verdict.zone === "green") return "var(--status-green)";
    if (verdict.zone === "yellow") return "var(--status-yellow)";
    return "var(--status-red)";
  });

  const zoneLabel = $derived.by(() => {
    if (verdict.zone === "green") return "Green zone";
    if (verdict.zone === "yellow") return "Yellow zone";
    return "Red zone";
  });

  const issueTag = $derived.by(() => {
    if (criticalCount > 0 && warningCount > 0) {
      return `${plural(criticalCount, "dealbreaker")} · ${plural(warningCount, "warning")}`;
    }
    if (criticalCount > 0) return plural(criticalCount, "dealbreaker");
    if (warningCount > 0) return plural(warningCount, "warning");
    return "0 dealbreakers";
  });

  // 28 calibration ticks + smooth SVG gauge arc (240deg sweep from -210deg to +30deg)
  const TICK_COUNT = 28;
  const RADIUS = 48;
  const ARC_TOTAL = (240 / 360) * 2 * Math.PI * RADIUS;
  const ARC_CIRCUMFERENCE = 2 * Math.PI * RADIUS;
  const activeArcLength = $derived((Math.max(0, Math.min(100, verdict.score)) / 100) * ARC_TOTAL);
  const filledTicks = $derived(
    Math.round((Math.max(0, Math.min(100, verdict.score)) / 100) * TICK_COUNT),
  );

  const dialTicks = $derived.by(() => {
    const cx = 66;
    const cy = 66;
    const rOuter = 61;
    const rInner = 56;
    return Array.from({ length: TICK_COUNT }, (_, i) => {
      const deg = -210 + (i / (TICK_COUNT - 1)) * 240;
      const rad = (deg * Math.PI) / 180;
      return {
        i,
        x1: (cx + Math.cos(rad) * rInner).toFixed(2),
        y1: (cy + Math.sin(rad) * rInner).toFixed(2),
        x2: (cx + Math.cos(rad) * rOuter).toFixed(2),
        y2: (cy + Math.sin(rad) * rOuter).toFixed(2),
        active: i < filledTicks,
      };
    });
  });

  async function copySummary() {
    const lines = [
      `GoodAsNew — ${modelTitle}`,
      `Verdict [${verdict.zone.toUpperCase()}]: ${verdict.headline} (${verdict.score}/100)`,
      verdict.summary,
    ];
    if (verdict.findings.length > 0) {
      lines.push("", "Key findings:");
      for (const f of verdict.findings.slice(0, 6)) {
        lines.push(`- ${f.title}: ${f.detail}`);
      }
    }
    await navigator.clipboard?.writeText(lines.join("\n")).catch(() => {});
    exportOpen = false;
    onNotify("Copied inspection summary", true);
  }

  async function handleExport(fmt: "md" | "html" | "json") {
    exportOpen = false;
    try {
      const content = await exportReportText(fmt, redact);
      const slug = modelTitle.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
      const mime =
        fmt === "md"
          ? "text/markdown;charset=utf-8"
          : fmt === "html"
            ? "text/html;charset=utf-8"
            : "application/json;charset=utf-8";
      downloadTextFile(`goodasnew-${slug || "report"}.${fmt}`, content, mime);
      onNotify(`Saved ${fmt.toUpperCase()} dossier`, true);
    } catch {
      onNotify("Export failed");
    }
  }

  async function toggleElevateHelp() {
    showElevateHelp = !showElevateHelp;
    if (showElevateHelp) {
      elevateCommand = await getElevateCommand();
    }
  }

  async function copyElevateCmd() {
    await navigator.clipboard?.writeText(elevateCommand).catch(() => {});
    onNotify("Copied elevated scan command");
  }

  function handleWindowClick() {
    if (exportOpen) exportOpen = false;
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === "Escape" && exportOpen) {
      exportOpen = false;
    }
  }
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<header class="flex flex-col gap-6 border-b border-[var(--border-hairline)] pb-8">
  <div class="flex flex-col justify-between gap-8 lg:flex-row lg:items-center">
    <div class="flex min-w-0 flex-1 flex-col gap-3">
      <div class="mono-telemetry flex flex-wrap items-center gap-3 text-[12px] text-[var(--text-secondary)]">
        <span class="inline-flex items-center gap-2 font-medium" style="color: {statusColor};">
          <span class="h-2 w-2 rounded-full" style="background: {statusColor};"></span>
          <span>{zoneLabel}</span>
        </span>
        <span class="text-[var(--text-muted)]">·</span>
        <span>{issueTag}</span>
        <span class="text-[var(--text-muted)]">·</span>
        <span>{report.probe_meta.scan_duration_ms} ms</span>
        {#if source !== "live"}
          <span class="text-[var(--text-muted)]">·</span>
          <span class="text-[var(--text-muted)]">Sample fixture</span>
        {/if}
      </div>

      <!-- Split-tone Display Headline -->
      <h1 class="flex flex-wrap items-baseline gap-3 text-[36px] leading-[1.08] tracking-[-0.025em]">
        <span class="font-normal text-[var(--text-primary)]">{verdict.headline}</span>
        <span class="mono-telemetry font-light text-[var(--text-muted)]">{displayedScore}</span>
      </h1>

      <p class="max-w-[58ch] text-[14px] leading-[1.55] text-[var(--text-secondary)]">
        {verdict.summary}
      </p>

      <div
        class="mono-telemetry flex flex-wrap items-center gap-x-3 gap-y-1 text-[13px] text-[var(--text-muted)]"
      >
        <span class="font-medium break-words text-[var(--text-primary)]">{modelTitle}</span>
        <span>·</span>
        <span>{report.probe_meta.os_version} ({report.probe_meta.architecture})</span>
        {#if report.identity.serial_number}
          <span>·</span>
          <span>S/N {report.identity.serial_number}</span>
        {/if}
      </div>

      <!-- One Primary + One Secondary Action -->
      <div class="flex flex-wrap items-center gap-3 pt-1">
        <button
          type="button"
          onclick={onOpenListingCard}
          class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-4 text-[14px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Image size={16} strokeWidth={1.5} />
          <span>Listing card</span>
        </button>

        <div class="relative" onclick={(e) => e.stopPropagation()} role="presentation">
          <button
            type="button"
            onclick={() => (exportOpen = !exportOpen)}
            aria-expanded={exportOpen}
            class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 text-[14px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
          >
            <Download size={16} strokeWidth={1.5} />
            <span>Export</span>
            <ChevronDown size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
          </button>

          {#if exportOpen}
            <div
              class="popover-surface absolute left-0 z-30 mt-2 flex w-56 flex-col gap-1 rounded-xl p-1"
              role="menu"
            >
              <button
                type="button"
                onclick={copySummary}
                class="flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-3 text-left text-[13px] text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
              >
                <Copy size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
                <span>Copy summary</span>
              </button>
              <button
                type="button"
                onclick={() => handleExport("html")}
                class="flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-3 text-left text-[13px] text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
              >
                <Download size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
                <span>HTML report</span>
              </button>
              <button
                type="button"
                onclick={() => handleExport("md")}
                class="flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-3 text-left text-[13px] text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
              >
                <Download size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
                <span>Markdown dossier</span>
              </button>
              <button
                type="button"
                onclick={() => handleExport("json")}
                class="flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-3 text-left text-[13px] text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
              >
                <Download size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
                <span>JSON snapshot</span>
              </button>
            </div>
          {/if}
        </div>
      </div>
    </div>

    <!-- Borderless Calibrated Instrument Arc (Moment #1) -->
    <div
      class="relative flex h-[132px] w-[132px] shrink-0 items-center justify-center"
      aria-label={`Condition score ${verdict.score} out of 100`}
    >
      <svg viewBox="0 0 132 132" class="h-full w-full" aria-hidden="true">
        {#each dialTicks as t (t.i)}
          <line
            x1={t.x1}
            y1={t.y1}
            x2={t.x2}
            y2={t.y2}
            stroke={t.active ? statusColor : "var(--border-strong)"}
            stroke-width={t.active ? "1.6" : "1"}
            stroke-linecap="round"
            style="transition: stroke 260ms var(--ease-out);"
          />
        {/each}

        <!-- Base track arc -->
        <circle
          cx="66"
          cy="66"
          r={RADIUS}
          fill="none"
          stroke="var(--border-hairline)"
          stroke-width="4"
          stroke-dasharray={`${ARC_TOTAL} ${ARC_CIRCUMFERENCE}`}
          stroke-linecap="round"
          transform="rotate(150 66 66)"
        />

        <!-- Active animated score arc -->
        <circle
          cx="66"
          cy="66"
          r={RADIUS}
          fill="none"
          stroke={statusColor}
          stroke-width="4"
          stroke-dasharray={`${activeArcLength} ${ARC_CIRCUMFERENCE}`}
          stroke-linecap="round"
          transform="rotate(150 66 66)"
          style="transition: stroke-dasharray 420ms var(--ease-out), stroke 260ms var(--ease-out);"
        />
      </svg>

      <div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center pt-1">
        <span class="mono-telemetry text-[28px] leading-none font-medium text-[var(--text-primary)]">
          {displayedScore}
        </span>
        <span class="mono-telemetry mt-1 text-[11px] text-[var(--text-muted)]">/ 100</span>
      </div>
    </div>
  </div>

  {#if report.probe_meta.locked_metrics.length > 0}
    <div class="surface-lit flex flex-col gap-3 rounded-xl px-4 py-3">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="flex items-center gap-2 text-[13px] text-[var(--text-secondary)]">
          <Lock size={16} strokeWidth={1.5} class="shrink-0 text-[var(--text-muted)]" />
          <span>
            <strong class="font-medium text-[var(--text-primary)]">
              {plural(report.probe_meta.locked_metrics.length, "low-level metric")}
            </strong>
            locked at
            <span class="mono-telemetry">{report.probe_meta.privilege_tier}</span> privileges
          </span>
        </div>

        <div class="flex items-center gap-3">
          {#if source === "live"}
            <button
              type="button"
              onclick={onRunElevatedScan}
              disabled={elevating}
              class="pressable inline-flex h-8 cursor-pointer items-center rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
            >
              {elevating ? "Authenticating" : "Run elevated scan"}
            </button>
          {/if}

          <button
            type="button"
            onclick={toggleElevateHelp}
            class="cursor-pointer text-[12px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
          >
            {showElevateHelp ? "Hide CLI" : "CLI command"}
          </button>
        </div>
      </div>

      {#if showElevateHelp}
        <div class="flex flex-col gap-2 border-t border-[var(--border-hairline)] pt-3 text-[13px]">
          <p class="text-[var(--text-muted)]">
            Locked fields:
            <span class="mono-telemetry text-[var(--text-secondary)]">
              {report.probe_meta.locked_metrics.map((m) => m.field_path).join(", ")}
            </span>
          </p>
          <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg bg-[var(--bg-canvas)] px-3 py-2">
            <code class="mono-telemetry break-all text-[12px] text-[var(--text-primary)]">
              {elevateCommand}
            </code>
            <button
              type="button"
              onclick={copyElevateCmd}
              class="pressable inline-flex cursor-pointer items-center gap-2 text-[12px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            >
              <Copy size={16} strokeWidth={1.5} />
              <span>Copy</span>
            </button>
          </div>
        </div>
      {/if}
    </div>
  {/if}
</header>
