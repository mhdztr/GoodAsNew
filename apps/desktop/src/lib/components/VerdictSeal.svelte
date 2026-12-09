<script lang="ts">
  import {
    AlertTriangle,
    Check,
    CheckCircle2,
    ChevronDown,
    ChevronUp,
    Copy,
    Download,
    Image,
    Lock,
    ShieldAlert,
  } from "lucide-svelte";
  import { downloadTextFile, formatIdentityTitle } from "../format";
  import { exportReportText, getElevateCommand } from "../api";
  import type { SystemReport, Verdict } from "../types";

  interface Props {
    source: string;
    report: SystemReport;
    verdict: Verdict;
    redact: boolean;
    onOpenListingCard: () => void;
  }

  let { source, report, verdict, redact, onOpenListingCard }: Props = $props();

  let copiedState = $state<"idle" | "summary" | "elevate">("idle");
  let exportStatus = $state<string | null>(null);
  let showElevateHelp = $state(false);
  let elevateCommand = $state("sudo -E goodasnew --full");

  const modelTitle = $derived(formatIdentityTitle(report.identity));
  const criticalCount = $derived(
    verdict.findings.filter((f) => f.severity === "critical").length,
  );
  const warningCount = $derived(
    verdict.findings.filter((f) => f.severity === "warning").length,
  );

  const sealStyle = $derived.by(() => {
    if (verdict.zone === "green") {
      return "background: var(--status-green-tint); border-color: var(--status-green-border);";
    }
    if (verdict.zone === "yellow") {
      return "background: var(--status-yellow-tint); border-color: var(--status-yellow-border);";
    }
    return "background: var(--status-red-tint); border-color: var(--status-red-border);";
  });

  const accentColor = $derived.by(() => {
    if (verdict.zone === "green") return "var(--status-green)";
    if (verdict.zone === "yellow") return "var(--status-yellow)";
    return "var(--status-red)";
  });

  const zoneLabel = $derived.by(() => {
    if (verdict.zone === "green") return "Green zone";
    if (verdict.zone === "yellow") return "Yellow zone";
    return "Red zone";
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
    copiedState = "summary";
    setTimeout(() => {
      if (copiedState === "summary") copiedState = "idle";
    }, 1800);
  }

  async function handleExport(fmt: "md" | "html" | "json") {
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
      exportStatus = fmt.toUpperCase();
      setTimeout(() => {
        exportStatus = null;
      }, 1800);
    } catch {
      exportStatus = "Failed";
      setTimeout(() => {
        exportStatus = null;
      }, 2000);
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
    copiedState = "elevate";
    setTimeout(() => {
      if (copiedState === "elevate") copiedState = "idle";
    }, 1800);
  }
</script>

<section class="flex flex-col gap-4 rounded-2xl border p-5 sm:p-6" style={sealStyle}>
  <div class="flex flex-col justify-between gap-4 lg:flex-row lg:items-start">
    <div class="flex min-w-0 flex-1 flex-col gap-2">
      <div class="flex flex-wrap items-center gap-2.5">
        {#if verdict.zone === "green"}
          <CheckCircle2 size={18} strokeWidth={1.5} style="color: {accentColor};" />
        {:else if verdict.zone === "yellow"}
          <AlertTriangle size={18} strokeWidth={1.5} style="color: {accentColor};" />
        {:else}
          <ShieldAlert size={18} strokeWidth={1.5} style="color: {accentColor};" />
        {/if}

        <span class="mono-telemetry text-xs font-medium" style="color: {accentColor};">
          {zoneLabel} · Score {verdict.score}/100
        </span>

        {#if source !== "live"}
          <span
            class="mono-telemetry rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2 py-0.5 text-[11px] text-[var(--text-secondary)]"
          >
            Sample fixture
          </span>
        {/if}
      </div>

      <h2
        class="text-2xl font-semibold tracking-[-0.02em] text-[var(--text-primary)]"
      >
        {verdict.headline}
      </h2>

      <p class="max-w-3xl text-sm leading-relaxed text-[var(--text-secondary)]">
        {verdict.summary}
      </p>

      <div
        class="mono-telemetry mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-[var(--text-muted)]"
      >
        <span class="font-medium break-words text-[var(--text-primary)]">{modelTitle}</span>
        <span>·</span>
        <span>{report.probe_meta.os_version} ({report.probe_meta.architecture})</span>
        <span>·</span>
        <span>{report.probe_meta.scan_duration_ms} ms scan</span>
        {#if report.identity.serial_number}
          <span>·</span>
          <span>S/N {report.identity.serial_number}</span>
        {/if}
      </div>
    </div>

    <div class="flex shrink-0 flex-col items-start gap-2.5 lg:items-end">
      <div class="mono-telemetry flex items-center gap-2 text-xs text-[var(--text-secondary)]">
        {#if criticalCount > 0}
          <span style="color: var(--status-red);">{criticalCount} dealbreaker(s)</span>
        {/if}
        {#if warningCount > 0}
          <span style="color: var(--status-yellow);">{warningCount} warning(s)</span>
        {/if}
        {#if criticalCount === 0 && warningCount === 0}
          <span style="color: var(--status-green);">0 dealbreakers</span>
        {/if}
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          onclick={copySummary}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-2.5 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-elevated)]"
        >
          {#if copiedState === "summary"}
            <Check size={14} strokeWidth={1.5} style="color: var(--status-green);" />
            <span>Copied</span>
          {:else}
            <Copy size={14} strokeWidth={1.5} />
            <span>Copy summary</span>
          {/if}
        </button>

        <button
          type="button"
          onclick={onOpenListingCard}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-2.5 text-xs font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Image size={14} strokeWidth={1.5} />
          <span>Listing card PNG</span>
        </button>

        <button
          type="button"
          onclick={() => handleExport("html")}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2.5 text-xs font-medium text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
        >
          <Download size={14} strokeWidth={1.5} />
          <span>{exportStatus === "HTML" ? "Saved HTML" : "HTML"}</span>
        </button>

        <button
          type="button"
          onclick={() => handleExport("md")}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2.5 text-xs font-medium text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
        >
          <Download size={14} strokeWidth={1.5} />
          <span>{exportStatus === "MD" ? "Saved MD" : "MD"}</span>
        </button>

        <button
          type="button"
          onclick={() => handleExport("json")}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2.5 text-xs font-medium text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
        >
          <Download size={14} strokeWidth={1.5} />
          <span>{exportStatus === "JSON" ? "Saved JSON" : "JSON"}</span>
        </button>
      </div>
    </div>
  </div>

  {#if report.probe_meta.locked_metrics.length > 0}
    <div
      class="flex flex-col gap-2 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-4 py-3"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2 text-xs text-[var(--text-secondary)]">
          <Lock size={14} strokeWidth={1.5} class="shrink-0 text-[var(--text-muted)]" />
          <span>
            <strong class="font-medium text-[var(--text-primary)]">
              {report.probe_meta.locked_metrics.length}
            </strong>
            low-level metric(s) locked at
            <span class="mono-telemetry">{report.probe_meta.privilege_tier}</span> privileges
          </span>
        </div>

        <button
          type="button"
          onclick={toggleElevateHelp}
          class="pressable inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-[var(--text-primary)] hover:underline"
        >
          <span>Unlock deep scan</span>
          {#if showElevateHelp}
            <ChevronUp size={14} strokeWidth={1.5} />
          {:else}
            <ChevronDown size={14} strokeWidth={1.5} />
          {/if}
        </button>
      </div>

      {#if showElevateHelp}
        <div class="flex flex-col gap-2 border-t border-[var(--border-hairline)] pt-2 text-xs">
          <p class="text-[var(--text-muted)]">
            Locked fields:
            <span class="mono-telemetry text-[var(--text-secondary)]">
              {report.probe_meta.locked_metrics.map((m) => m.field_path).join(", ")}
            </span>
          </p>
          <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg bg-[var(--bg-canvas)] px-3 py-2">
            <code class="mono-telemetry break-all text-xs text-[var(--text-primary)]">{elevateCommand}</code>
            <button
              type="button"
              onclick={copyElevateCmd}
              class="pressable inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            >
              {#if copiedState === "elevate"}
                <Check size={13} strokeWidth={1.5} style="color: var(--status-green);" />
                <span>Copied</span>
              {:else}
                <Copy size={13} strokeWidth={1.5} />
                <span>Copy command</span>
              {/if}
            </button>
          </div>
        </div>
      {/if}
    </div>
  {/if}
</section>

