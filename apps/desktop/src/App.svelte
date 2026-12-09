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
  import Sidebar from "./lib/components/Sidebar.svelte";
  import VerdictInstrument from "./lib/components/VerdictInstrument.svelte";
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
    if (
      isTyping ||
      event.metaKey ||
      event.ctrlKey ||
      event.altKey ||
      activeTab === "meetup_tests"
    ) {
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

<div class="flex h-screen w-screen overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
  <Sidebar
    {activeTab}
    onTabChange={(tab) => (activeTab = tab)}
    {source}
    {fixtures}
    onSourceChange={handleSourceChange}
    {scan}
    {redact}
    onToggleRedact={handleToggleRedact}
    {theme}
    onToggleTheme={handleToggleTheme}
    {loading}
    onRescan={() => runActiveSource(source, redact)}
  />

  <main class="flex-1 overflow-y-auto">
    <div class="mx-auto flex w-full max-w-[1160px] flex-col gap-8 p-6 lg:p-8">
      {#if errorMsg}
        <section
          class="flex items-center justify-between gap-4 rounded-xl border border-[var(--status-red-border)] bg-[var(--status-red-tint)] p-4 text-[13px]"
        >
          <div class="flex items-center gap-2 text-[var(--text-primary)]">
            <AlertCircle size={16} strokeWidth={1.5} class="shrink-0 text-[var(--text-secondary)]" />
            <span>Hardware scan failed: {errorMsg}</span>
          </div>
          <button
            type="button"
            onclick={() => runActiveSource(source, redact)}
            class="pressable h-9 shrink-0 cursor-pointer rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 font-medium text-[var(--text-primary)]"
          >
            Retry
          </button>
        </section>
      {/if}

      {#if loading && !scan}
        <section class="bench-plate rounded-xl p-6">
          <p class="mono-telemetry text-[13px] text-[var(--text-secondary)]">
            Inspecting battery, storage, memory slots, display EDID, and ownership flags
          </p>
        </section>
      {:else if scan}
        {#if activeTab === "overview"}
          <div class="bench-enter flex flex-col gap-8">
            <VerdictInstrument
              {source}
              report={scan.report}
              verdict={scan.verdict}
              {redact}
              onOpenListingCard={() => (showListingCard = true)}
            />
            <ConciseView
              report={scan.report}
              verdict={scan.verdict}
              onOpenDeepDive={openDeepDive}
            />
          </div>
        {:else if activeTab === "deep_dive"}
          <div class="bench-enter">
            <DeepDiveView
              report={scan.report}
              initialCategory={deepDiveCategory}
              bind:searchInputEl
            />
          </div>
        {:else}
          <div class="bench-enter">
            <MeetupTestsView
              checklist={scan.report.physical_checklist}
              onSaveChecklist={handleSaveChecklist}
              onOpenListingCard={() => (showListingCard = true)}
            />
          </div>
        {/if}
      {/if}
    </div>
  </main>
</div>

{#if showListingCard && scan}
  <ListingCardModal
    report={scan.report}
    verdict={scan.verdict}
    initialTheme={theme}
    onClose={() => (showListingCard = false)}
  />
{/if}
