<script lang="ts">
  import { onMount } from "svelte";
  import { AlertCircle } from "lucide-svelte";
  import {
    listFixtures,
    loadFixture,
    runScan,
    setRedaction,
    updatePhysicalChecklist,
  } from "./lib/api";
  import ConciseView from "./lib/components/ConciseView.svelte";
  import DeepDiveView from "./lib/components/DeepDiveView.svelte";
  import ListingCardModal from "./lib/components/ListingCardModal.svelte";
  import MeetupTestsView from "./lib/components/MeetupTestsView.svelte";
  import TopBar from "./lib/components/TopBar.svelte";
  import VerdictSeal from "./lib/components/VerdictSeal.svelte";
  import type { FixtureMeta, PhysicalChecklist, ScanResult } from "./lib/types";

  let scan = $state<ScanResult | null>(null);
  let fixtures = $state<FixtureMeta[]>([]);
  let activeTab = $state<"overview" | "deep_dive" | "meetup_tests">("overview");
  let deepDiveCategory = $state("all");
  let source = $state("live");
  let redact = $state(true);
  let theme = $state<"dark" | "light">("dark");
  let loading = $state(true);
  let errorMsg = $state<string | null>(null);
  let showListingCard = $state(false);
  let searchInputEl = $state<HTMLInputElement | null>(null);

  async function runActiveSource(targetSource: string, currentRedact: boolean) {
    loading = true;
    errorMsg = null;
    try {
      scan =
        targetSource === "live"
          ? await runScan(currentRedact)
          : await loadFixture(targetSource, currentRedact);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      loading = false;
    }
  }

  async function handleSourceChange(nextSource: string) {
    source = nextSource;
    await runActiveSource(nextSource, redact);
  }

  async function handleToggleRedact() {
    const next = !redact;
    redact = next;
    if (!scan) return;
    try {
      scan = await setRedaction(source, next);
    } catch {
      await runActiveSource(source, next);
    }
  }

  async function handleSaveChecklist(nextChecklist: PhysicalChecklist) {
    if (!scan) return;
    try {
      scan = await updatePhysicalChecklist(nextChecklist, source, redact);
    } catch {
      scan = {
        ...scan,
        report: { ...scan.report, physical_checklist: nextChecklist },
      };
    }
  }

  function handleToggleTheme() {
    theme = theme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = theme;
  }

  function openDeepDive(category: string) {
    deepDiveCategory = category;
    activeTab = "deep_dive";
  }

  function handleKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    const isTyping =
      target?.tagName === "INPUT" ||
      target?.tagName === "TEXTAREA" ||
      target?.tagName === "SELECT";

    if (event.key === "Escape" && isTyping && target === searchInputEl) {
      target.blur();
      return;
    }
    if (isTyping || event.metaKey || event.ctrlKey || event.altKey || activeTab === "meetup_tests") {
      return;
    }

    if (event.key === "1") {
      activeTab = "overview";
    } else if (event.key === "2") {
      activeTab = "deep_dive";
    } else if (event.key === "3") {
      activeTab = "meetup_tests";
    } else if (event.key === "/") {
      event.preventDefault();
      activeTab = "deep_dive";
      queueMicrotask(() => searchInputEl?.focus());
    } else if (event.key === "r") {
      void runActiveSource(source, redact);
    }
  }

  onMount(async () => {
    document.documentElement.dataset.theme = theme;
    fixtures = await listFixtures().catch(() => []);
    await runActiveSource("live", redact);
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="mx-auto flex min-h-screen max-w-[1280px] flex-col gap-5 p-4 sm:p-6">
  <TopBar
    {activeTab}
    onTabChange={(tab) => (activeTab = tab)}
    {source}
    {fixtures}
    onSourceChange={handleSourceChange}
    {redact}
    onToggleRedact={handleToggleRedact}
    {theme}
    onToggleTheme={handleToggleTheme}
    {loading}
    onRescan={() => runActiveSource(source, redact)}
  />

  {#if errorMsg}
    <section
      class="flex items-center justify-between gap-4 rounded-xl border border-[var(--status-red-border)] bg-[var(--status-red-tint)] p-4 text-xs"
    >
      <div class="flex items-center gap-2 text-[var(--text-primary)]">
        <AlertCircle size={16} strokeWidth={1.5} style="color: var(--status-red);" />
        <span>Hardware scan failed: {errorMsg}</span>
      </div>
      <button
        type="button"
        onclick={() => runActiveSource(source, redact)}
        class="pressable cursor-pointer rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3 py-1.5 font-medium text-[var(--text-primary)]"
      >
        Retry
      </button>
    </section>
  {/if}

  {#if loading && !scan}
    <section class="flex flex-col gap-4">
      <div
        class="h-36 rounded-2xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-6"
      >
        <p class="mono-telemetry text-xs text-[var(--text-muted)]">
          Inspecting battery, storage, memory slots, display EDID, and ownership flags...
        </p>
      </div>
    </section>
  {:else if scan}
    <VerdictSeal
      {source}
      report={scan.report}
      verdict={scan.verdict}
      {redact}
      onOpenListingCard={() => (showListingCard = true)}
    />

    {#if activeTab === "overview"}
      <ConciseView report={scan.report} verdict={scan.verdict} onOpenDeepDive={openDeepDive} />
    {:else if activeTab === "deep_dive"}
      <DeepDiveView
        report={scan.report}
        initialCategory={deepDiveCategory}
        bind:searchInputEl
      />
    {:else}
      <MeetupTestsView
        checklist={scan.report.physical_checklist}
        onSaveChecklist={handleSaveChecklist}
      />
    {/if}
  {/if}

  <footer
    class="mono-telemetry mt-auto flex flex-wrap items-center justify-between gap-2 border-t border-[var(--border-hairline)] pt-4 text-[11px] text-[var(--text-muted)]"
  >
    <span>100% offline · Zero telemetry · MIT</span>
    <span>Shortcuts: 1 Overview · 2 Deep dive · 3 Meetup tests · / Filter · r Rescan</span>
  </footer>
</main>

{#if showListingCard && scan}
  <ListingCardModal
    report={scan.report}
    verdict={scan.verdict}
    initialTheme={theme}
    onClose={() => (showListingCard = false)}
  />
{/if}
