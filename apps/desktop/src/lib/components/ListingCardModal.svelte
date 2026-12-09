<script lang="ts">
  import { Check, Copy, Download, Moon, Sun, X } from "lucide-svelte";
  import { formatIdentityTitle } from "../format";
  import {
    canvasToPngBlob,
    downloadCanvasPng,
    renderListingCardCanvas,
  } from "../listingCard";
  import type { SystemReport, Verdict } from "../types";

  interface Props {
    report: SystemReport;
    verdict: Verdict;
    initialTheme: "dark" | "light";
    onClose: () => void;
  }

  let { report, verdict, initialTheme, onClose }: Props = $props();

  let cardThemeOverride = $state<"dark" | "light" | null>(null);
  const cardTheme = $derived(cardThemeOverride ?? initialTheme);
  let previewUrl = $state<string>("");
  let copyStatus = $state<"idle" | "copied" | "unsupported">("idle");
  let activeCanvas: HTMLCanvasElement | null = null;

  $effect(() => {
    const canvas = renderListingCardCanvas(report, verdict, cardTheme);
    activeCanvas = canvas;
    previewUrl = canvas.toDataURL("image/png");
  });

  async function handleDownload() {
    if (!activeCanvas) return;
    const slug = formatIdentityTitle(report.identity)
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "");
    await downloadCanvasPng(activeCanvas, `goodasnew-card-${slug || "laptop"}.png`);
  }

  async function handleCopyPng() {
    if (!activeCanvas) return;
    try {
      const blob = await canvasToPngBlob(activeCanvas);
      if (typeof ClipboardItem === "undefined" || !navigator.clipboard?.write) {
        copyStatus = "unsupported";
        return;
      }
      await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
      copyStatus = "copied";
      setTimeout(() => {
        if (copyStatus === "copied") copyStatus = "idle";
      }, 1800);
    } catch {
      copyStatus = "unsupported";
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") onClose();
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div
  class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
  role="dialog"
  aria-modal="true"
  aria-labelledby="listing-card-title"
  tabindex="-1"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
  onkeydown={(e) => {
    if (e.key === "Escape") onClose();
  }}
>
  <div
    class="flex w-full max-w-[920px] flex-col gap-4 rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-surface)] p-5"
  >
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h3 id="listing-card-title" class="text-sm font-semibold text-[var(--text-primary)]">
          Marketplace listing card (1200 x 675 PNG)
        </h3>
        <p class="text-xs text-[var(--text-muted)]">
          {report.probe_meta.redacted
            ? "Privacy Shield active — serials and MACs are masked on this card"
            : "Unredacted — toggle Privacy Shield on before posting publicly"}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          onclick={() => (cardThemeOverride = cardTheme === "dark" ? "light" : "dark")}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2.5 text-xs font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
        >
          {#if cardTheme === "dark"}
            <Sun size={14} strokeWidth={1.5} />
            <span>Light card</span>
          {:else}
            <Moon size={14} strokeWidth={1.5} />
            <span>Dark card</span>
          {/if}
        </button>

        <button
          type="button"
          onclick={handleCopyPng}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2.5 text-xs font-medium text-[var(--text-primary)] hover:border-[var(--border-strong)]"
        >
          {#if copyStatus === "copied"}
            <Check size={14} strokeWidth={1.5} style="color: var(--status-green);" />
            <span>Copied PNG</span>
          {:else if copyStatus === "unsupported"}
            <Copy size={14} strokeWidth={1.5} />
            <span>Use Download</span>
          {:else}
            <Copy size={14} strokeWidth={1.5} />
            <span>Copy PNG</span>
          {/if}
        </button>

        <button
          type="button"
          onclick={handleDownload}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-xs font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Download size={14} strokeWidth={1.5} />
          <span>Download PNG</span>
        </button>

        <button
          type="button"
          onclick={onClose}
          aria-label="Close listing card preview"
          class="pressable inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-hairline)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
        >
          <X size={15} strokeWidth={1.5} />
        </button>
      </div>
    </div>

    {#if previewUrl}
      <div class="overflow-hidden rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-canvas)]">
        <img
          src={previewUrl}
          alt="Generated marketplace listing summary card"
          class="block h-auto w-full"
        />
      </div>
    {/if}
  </div>
</div>
