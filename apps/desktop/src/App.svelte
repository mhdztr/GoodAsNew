<script lang="ts">
  import { onMount } from "svelte";
  import { AlertCircle, Eye, EyeOff, Moon, RefreshCw, Sun, Volume2, VolumeX } from "lucide-svelte";
  import {
    listFixtures,
    loadFixture,
    runElevatedScan,
    runScan,
    setRedaction,
    updatePhysicalChecklist,
  } from "./lib/api";
  import { isSoundEnabled, playConfirm, playTick, setSoundEnabled } from "./lib/sound";
  import CompareView from "./lib/components/CompareView.svelte";
  import ConciseView from "./lib/components/ConciseView.svelte";
  import DeepDiveView from "./lib/components/DeepDiveView.svelte";
  import ListingCardModal from "./lib/components/ListingCardModal.svelte";
  import MachineSwitcher from "./lib/components/MachineSwitcher.svelte";
  import MeetupTestsView from "./lib/components/MeetupTestsView.svelte";
  import ShortcutSheet from "./lib/components/ShortcutSheet.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import Toast from "./lib/components/Toast.svelte";
  import VerdictInstrument from "./lib/components/VerdictInstrument.svelte";
  import type { FixtureMeta, PhysicalChecklist, ScanResult } from "./lib/types";

  let scan = $state<ScanResult | null>(null);
  let fixtures = $state<FixtureMeta[]>([]);
  let activeTab = $state<"overview" | "deep_dive" | "meetup_tests" | "compare">("overview");
  let deepDiveCategory = $state("all");
  let source = $state("live");
  let redact = $state(true);
  let theme = $state<"dark" | "light">("dark");
  let soundOn = $state(isSoundEnabled());
  let loading = $state(true);
  let elevating = $state(false);
  let errorMsg = $state<string | null>(null);
  let showListingCard = $state(false);
  let showShortcuts = $state(false);
  let searchInputEl = $state<HTMLInputElement | null>(null);

  let toastMsg = $state<string | null>(null);
  let toastNonce = $state(0);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  function showToast(msg: string, chime = false) {
    toastMsg = msg;
    toastNonce += 1;
    if (chime) playConfirm();
    else playTick();
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toastMsg = null;
    }, 2400);
  }

  const activeTabLabel = $derived.by(() => {
    if (activeTab === "overview") return "Overview";
    if (activeTab === "deep_dive") return "Deep dive";
    if (activeTab === "compare") return "Compare";
    return "Meetup tests";
  });

  async function runActiveSource(targetSource: string, currentRedact: boolean, announce = false) {
    loading = true;
    errorMsg = null;
    try {
      scan =
        targetSource === "live"
          ? await runScan(currentRedact)
          : await loadFixture(targetSource, currentRedact);
      if (announce) {
        showToast(
          targetSource === "live"
            ? `Scan updated (${scan.report.probe_meta.scan_duration_ms} ms)`
            : "Loaded sample snapshot",
          true,
        );
      }
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      loading = false;
    }
  }

  async function handleElevatedScan() {
    if (elevating) return;
    elevating = true;
    try {
      const next = await runElevatedScan(redact);
      source = "live";
      scan = next;
      errorMsg = null;
      showToast("Elevated scan complete — full telemetry verified", true);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.toLowerCase().includes("cancel")) {
        showToast("Authentication cancelled");
      } else {
        errorMsg = msg;
      }
    } finally {
      elevating = false;
    }
  }

  async function handleSourceChange(nextSource: string) {
    source = nextSource;
    playTick();
    await runActiveSource(nextSource, redact, false);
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
    showToast(next ? "Privacy shield enabled" : "Privacy shield off (serials visible)");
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
    playTick();
  }

  function handleToggleSound() {
    const next = !soundOn;
    soundOn = next;
    setSoundEnabled(next);
    if (next) {
      showToast("UI sounds enabled");
    } else {
      toastMsg = "UI sounds muted";
      toastNonce += 1;
      if (toastTimer) clearTimeout(toastTimer);
      toastTimer = setTimeout(() => {
        toastMsg = null;
      }, 1800);
    }
  }

  function openDeepDive(category: string) {
    deepDiveCategory = category;
    activeTab = "deep_dive";
    playTick();
  }

  function openSearch() {
    activeTab = "deep_dive";
    playTick();
    queueMicrotask(() => searchInputEl?.focus());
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
      playTick();
    } else if (event.key === "2") {
      activeTab = "deep_dive";
      playTick();
    } else if (event.key === "3") {
      activeTab = "meetup_tests";
      playTick();
    } else if (event.key === "4") {
      activeTab = "compare";
      playTick();
    } else if (event.key === "/") {
      event.preventDefault();
      openSearch();
    } else if (event.key === "r") {
      void runActiveSource(source, redact, true);
    } else if (event.key === "p") {
      void handleToggleRedact();
    } else if (event.key === "t") {
      handleToggleTheme();
    } else if (event.key === "l" && scan) {
      showListingCard = true;
      playTick();
    } else if (event.key === "s") {
      handleToggleSound();
    } else if (event.key === "?") {
      showShortcuts = !showShortcuts;
      playTick();
    }
  }

  onMount(async () => {
    document.documentElement.dataset.theme = theme;
    fixtures = await listFixtures().catch(() => []);
    await runActiveSource("live", redact, false);
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="flex h-screen w-screen overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
  <Sidebar
    {activeTab}
    onTabChange={(tab) => {
      activeTab = tab;
      playTick();
    }}
    onOpenSearch={openSearch}
    onOpenSubsystem={openDeepDive}
    onOpenShortcuts={() => {
      showShortcuts = true;
      playTick();
    }}
    {scan}
  />

  <div class="flex min-w-0 flex-1 flex-col overflow-hidden">
    <!-- Serene 56px Top Utility Bar -->
    <header
      class="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-[var(--border-hairline)] px-6 lg:px-8"
    >
      <div class="flex items-center gap-3">
        <span class="text-[14px] font-medium text-[var(--text-primary)]">{activeTabLabel}</span>
        <span class="text-[var(--text-muted)]">/</span>
        <MachineSwitcher {source} {fixtures} onSelect={handleSourceChange} />
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={handleToggleRedact}
          title="Toggle privacy shield (P)"
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border px-3 text-[12px] font-medium {redact
            ? 'border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]'
            : 'border-[var(--status-yellow-border)] bg-[var(--status-yellow-tint)] text-[var(--status-yellow)]'}"
        >
          {#if redact}
            <EyeOff size={16} strokeWidth={1.5} />
            <span>Privacy on</span>
          {:else}
            <Eye size={16} strokeWidth={1.5} />
            <span>Unredacted</span>
          {/if}
        </button>

        <button
          type="button"
          onclick={handleToggleSound}
          aria-label={soundOn ? "Mute UI sounds" : "Enable UI sounds"}
          title={soundOn ? "UI sounds on (S)" : "UI sounds muted (S)"}
          class="pressable inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] {soundOn
            ? 'text-[var(--text-primary)]'
            : 'text-[var(--text-muted)]'} hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
        >
          {#if soundOn}
            <Volume2 size={16} strokeWidth={1.5} />
          {:else}
            <VolumeX size={16} strokeWidth={1.5} />
          {/if}
        </button>

        <button
          type="button"
          onclick={handleToggleTheme}
          aria-label={theme === "dark" ? "Switch to light theme" : "Switch to dark theme"}
          title={theme === "dark" ? "Light theme (T)" : "Dark theme (T)"}
          class="pressable inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-secondary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
        >
          {#if theme === "dark"}
            <Sun size={16} strokeWidth={1.5} />
          {:else}
            <Moon size={16} strokeWidth={1.5} />
          {/if}
        </button>

        <button
          type="button"
          onclick={() => runActiveSource(source, redact, true)}
          disabled={loading}
          title="Rescan hardware (R)"
          class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
        >
          <RefreshCw size={16} strokeWidth={1.5} />
          <span>{loading ? "Scanning" : "Rescan"}</span>
        </button>
      </div>
    </header>

    <!-- Scrollable Bench Canvas -->
    <main class="flex-1 overflow-y-auto">
      <div class="mx-auto flex w-full max-w-[1140px] flex-col gap-8 p-6 lg:p-8">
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
              onclick={() => runActiveSource(source, redact, true)}
              class="pressable h-9 shrink-0 cursor-pointer rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-4 font-medium text-[var(--text-primary)]"
            >
              Retry
            </button>
          </section>
        {/if}

        {#if loading && !scan}
          <section class="surface-lit rounded-xl p-6">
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
                {elevating}
                onRunElevatedScan={handleElevatedScan}
                onOpenListingCard={() => {
                  showListingCard = true;
                  playTick();
                }}
                onNotify={showToast}
              />
              <ConciseView
                report={scan.report}
                verdict={scan.verdict}
                {redact}
                {source}
                onOpenDeepDive={openDeepDive}
                onNotify={showToast}
              />
            </div>
          {:else if activeTab === "deep_dive"}
            <div class="bench-enter">
              <DeepDiveView
                {source}
                report={scan.report}
                {elevating}
                onRunElevatedScan={handleElevatedScan}
                initialCategory={deepDiveCategory}
                bind:searchInputEl
                onNotify={showToast}
              />
            </div>
          {:else if activeTab === "compare"}
            <div class="bench-enter">
              <CompareView
                {fixtures}
                {redact}
                {source}
                onNotify={showToast}
              />
            </div>
          {:else}
            <div class="bench-enter">
              <MeetupTestsView
                checklist={scan.report.physical_checklist}
                expectedRefreshHz={scan.report.displays.find((d) => d.is_internal)?.refresh_hz ?? scan.report.displays[0]?.refresh_hz ?? null}
                onSaveChecklist={handleSaveChecklist}
                onOpenListingCard={() => {
                  showListingCard = true;
                  playTick();
                }}
                onNotify={showToast}
              />
            </div>
          {/if}
        {/if}
      </div>
    </main>
  </div>
</div>

{#if showListingCard && scan}
  <ListingCardModal
    report={scan.report}
    verdict={scan.verdict}
    initialTheme={theme}
    onClose={() => (showListingCard = false)}
    onNotify={showToast}
  />
{/if}

{#if showShortcuts}
  <ShortcutSheet onClose={() => (showShortcuts = false)} />
{/if}

<Toast message={toastMsg} nonce={toastNonce} />
