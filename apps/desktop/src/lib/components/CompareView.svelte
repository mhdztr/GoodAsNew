<script lang="ts">
  import { onMount } from "svelte";
  import {
    BookmarkPlus,
    CheckCircle2,
    Download,
    FileJson,
    Scale,
    ShieldAlert,
    ShieldCheck,
    Trash2,
    Upload,
  } from "lucide-svelte";
  import {
    compareWithFixture,
    compareWithHistory,
    compareWithJson,
    deleteHistoryEntry,
    exportHistoryCsv,
    listHistory,
    saveToHistory,
    verifyReportJson,
  } from "../api";
  import { downloadTextFile } from "../format";
  import type {
    FixtureMeta,
    HistoryEntry,
    ReportComparison,
    VerdictZone,
    VerifyResult,
  } from "../types";

  interface Props {
    fixtures: FixtureMeta[];
    redact: boolean;
    source: string;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { fixtures, redact, source, onNotify }: Props = $props();

  let selectedFixture = $state("needs_heavy_work_xps");
  let comparison = $state<ReportComparison | null>(null);
  let compareError = $state<string | null>(null);
  let compareLoading = $state(false);
  let uploadedFileName = $state<string | null>(null);

  // Verification panel state
  let verifyCodeInput = $state("");
  let verifyFileName = $state<string | null>(null);
  let verifyRawJson = $state<string | null>(null);
  let verifyResult = $state<VerifyResult | null>(null);
  let verifyError = $state<string | null>(null);

  // Opt-in local inspection log state
  let historyEntries = $state<HistoryEntry[]>([]);
  let savingLog = $state(false);

  async function refreshHistory() {
    historyEntries = await listHistory().catch(() => []);
  }

  onMount(() => {
    void refreshHistory();
  });

  async function handleSaveToLog() {
    savingLog = true;
    try {
      const saved = await saveToHistory(redact);
      await refreshHistory();
      onNotify(`Saved ${saved.model_label} to inspection log`, true);
    } catch (err) {
      onNotify(err instanceof Error ? err.message : "Failed saving snapshot");
    } finally {
      savingLog = false;
    }
  }

  async function handleCompareHistory(entry: HistoryEntry) {
    compareLoading = true;
    compareError = null;
    try {
      comparison = await compareWithHistory(entry.filename, redact);
      uploadedFileName = entry.model_label;
      onNotify(`Comparing against ${entry.model_label}`);
    } catch (err) {
      compareError = err instanceof Error ? err.message : String(err);
    } finally {
      compareLoading = false;
    }
  }

  async function handleDeleteHistory(entry: HistoryEntry) {
    try {
      await deleteHistoryEntry(entry.filename);
      await refreshHistory();
      onNotify(`Removed ${entry.model_label} from log`);
    } catch {
      onNotify("Could not remove entry");
    }
  }

  async function handleExportCsv() {
    try {
      const csv = await exportHistoryCsv();
      downloadTextFile("goodasnew-inventory.csv", csv, "text/csv;charset=utf-8");
      onNotify("Exported inventory CSV", true);
    } catch {
      onNotify("CSV export failed");
    }
  }

  function zoneColor(zone: VerdictZone): string {
    if (zone === "green") return "var(--status-green)";
    if (zone === "yellow") return "var(--status-yellow)";
    return "var(--status-red)";
  }

  async function runFixtureCompare(fixtureId: string) {
    compareLoading = true;
    compareError = null;
    uploadedFileName = null;
    try {
      comparison = await compareWithFixture(fixtureId, redact);
    } catch (err) {
      compareError = err instanceof Error ? err.message : String(err);
    } finally {
      compareLoading = false;
    }
  }

  $effect(() => {
    void source;
    void redact;
    if (!uploadedFileName && selectedFixture) {
      void runFixtureCompare(selectedFixture);
    }
  });

  async function handleCompareFileChange(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    compareLoading = true;
    compareError = null;
    try {
      const text = await file.text();
      comparison = await compareWithJson(text, redact);
      uploadedFileName = file.name;
      onNotify(`Comparing against ${file.name}`, true);
    } catch (err) {
      compareError = err instanceof Error ? err.message : String(err);
    } finally {
      compareLoading = false;
      input.value = "";
    }
  }

  async function handleVerifyFileChange(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    verifyError = null;
    try {
      verifyRawJson = await file.text();
      verifyFileName = file.name;
      await runVerification();
    } catch (err) {
      verifyError = err instanceof Error ? err.message : String(err);
    } finally {
      input.value = "";
    }
  }

  async function runVerification() {
    if (!verifyRawJson) return;
    verifyError = null;
    try {
      const expected = verifyCodeInput.trim() || null;
      verifyResult = await verifyReportJson(verifyRawJson, expected);
      onNotify(
        verifyResult.verified ? "Snapshot integrity verified" : "Receipt mismatch detected",
        verifyResult.verified,
      );
    } catch (err) {
      verifyResult = null;
      verifyError = err instanceof Error ? err.message : String(err);
    }
  }
</script>

<div class="flex flex-col gap-6">
  <!-- Header -->
  <header
    class="flex flex-wrap items-end justify-between gap-4 border-b border-[var(--border-hairline)] pb-6"
  >
    <div class="flex flex-col gap-1">
      <h1 class="text-[28px] leading-[1.15] font-normal tracking-[-0.02em] text-[var(--text-primary)]">
        Compare &amp; verify
      </h1>
      <p class="text-[14px] text-[var(--text-secondary)]">
        Compare the active laptop side-by-side against another snapshot, or verify a seller's SHA-256 receipt offline
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <select
        bind:value={selectedFixture}
        onchange={() => runFixtureCompare(selectedFixture)}
        aria-label="Compare against sample snapshot"
        class="h-9 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3 text-[13px] text-[var(--text-primary)] focus:border-[var(--border-strong)] focus:outline-none"
      >
        {#each fixtures as fx (fx.id)}
          <option value={fx.id}>Sample: {fx.label}</option>
        {/each}
      </select>

      <label
        class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
      >
        <Upload size={15} strokeWidth={1.5} />
        <span>Load JSON snapshot</span>
        <input
          type="file"
          accept=".json,application/json"
          onchange={handleCompareFileChange}
          class="hidden"
        />
      </label>
    </div>
  </header>

  <!-- Side-by-Side Comparison Ledger -->
  <section class="surface-lit flex flex-col gap-5 rounded-xl p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <Scale size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Side-by-side comparison
        </h2>
        {#if uploadedFileName}
          <span class="mono-telemetry text-[12px] text-[var(--text-muted)]">
            · {uploadedFileName}
          </span>
        {/if}
      </div>

      {#if comparison}
        <span class="tabular-nums text-[12px] text-[var(--text-secondary)]">
          {#if comparison.score_delta > 0}
            Active laptop leads by +{comparison.score_delta} pts
          {:else if comparison.score_delta < 0}
            Compared snapshot leads by +{Math.abs(comparison.score_delta)} pts
          {:else}
            Tied condition score
          {/if}
        </span>
      {/if}
    </div>

    {#if compareError}
      <div
        class="rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-4 py-3 text-[13px]"
        style="color: var(--status-red);"
      >
        {compareError}
      </div>
    {:else if compareLoading && !comparison}
      <p class="text-[13px] text-[var(--text-muted)]">Comparing hardware telemetry…</p>
    {:else if comparison}
      <!-- Score Summary Header -->
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <div class="flex items-baseline justify-between rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-4 py-3">
          <div class="min-w-0">
            <span class="text-[11px] text-[var(--text-muted)]">Active machine</span>
            <p class="truncate text-[15px] font-medium text-[var(--text-primary)]">
              {comparison.left_title}
            </p>
          </div>
          <span
            class="tabular-nums text-[22px] font-medium"
            style="color: {zoneColor(comparison.left_zone)};"
          >
            {comparison.left_score}
          </span>
        </div>

        <div class="flex items-baseline justify-between rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-4 py-3">
          <div class="min-w-0">
            <span class="text-[11px] text-[var(--text-muted)]">Compared snapshot</span>
            <p class="truncate text-[15px] font-medium text-[var(--text-primary)]">
              {comparison.right_title}
            </p>
          </div>
          <span
            class="tabular-nums text-[22px] font-medium"
            style="color: {zoneColor(comparison.right_zone)};"
          >
            {comparison.right_score}
          </span>
        </div>
      </div>

      <!-- Ledger Table -->
      <div class="overflow-x-auto rounded-lg border border-[var(--border-hairline)]">
        <table class="w-full border-collapse text-left text-[13px]">
          <thead>
            <tr class="border-b border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[12px] text-[var(--text-muted)]">
              <th class="px-4 py-2.5 font-medium">Subsystem</th>
              <th class="px-4 py-2.5 font-medium">Metric</th>
              <th class="px-4 py-2.5 font-medium">{comparison.left_title}</th>
              <th class="px-4 py-2.5 font-medium">{comparison.right_title}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-[var(--border-hairline)]">
            {#each comparison.rows as row (`${row.subsystem}-${row.metric}`)}
              <tr class="hover:bg-[var(--bg-raised)]/30">
                <td class="px-4 py-2.5 text-[var(--text-muted)]">{row.subsystem}</td>
                <td class="px-4 py-2.5 text-[var(--text-secondary)]">{row.metric}</td>
                <td
                  class="tabular-nums px-4 py-2.5 {row.winner === 'left'
                    ? 'font-medium text-[var(--status-green)]'
                    : 'text-[var(--text-primary)]'}"
                >
                  {row.left_val}
                </td>
                <td
                  class="tabular-nums px-4 py-2.5 {row.winner === 'right'
                    ? 'font-medium text-[var(--status-green)]'
                    : 'text-[var(--text-primary)]'}"
                >
                  {row.right_val}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>

  <!-- Offline SHA-256 Receipt Verifier -->
  <section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <FileJson size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Verify JSON snapshot receipt
        </h2>
      </div>
      <span class="text-[12px] text-[var(--text-muted)]">
        Checks whether a seller's exported JSON was altered after scanning
      </span>
    </div>

    <div class="flex flex-wrap items-center gap-3">
      <label
        class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
      >
        <Upload size={15} strokeWidth={1.5} />
        <span>{verifyFileName ? verifyFileName : "Choose JSON file"}</span>
        <input
          type="file"
          accept=".json,application/json"
          onchange={handleVerifyFileChange}
          class="hidden"
        />
      </label>

      <input
        type="text"
        bind:value={verifyCodeInput}
        placeholder="Optional receipt code (GAN-XXXX-XXXX-XXXX)"
        class="mono-telemetry h-9 min-w-[260px] flex-1 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-[12px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--border-strong)] focus:outline-none"
      />

      <button
        type="button"
        disabled={!verifyRawJson}
        onclick={runVerification}
        class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-4 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-40"
      >
        <CheckCircle2 size={15} strokeWidth={1.5} />
        <span>Verify</span>
      </button>
    </div>

    {#if verifyError}
      <div
        class="rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-4 py-3 text-[13px]"
        style="color: var(--status-red);"
      >
        {verifyError}
      </div>
    {:else if verifyResult}
      <div
        class="flex flex-wrap items-center justify-between gap-3 rounded-lg border px-4 py-3"
        style={verifyResult.verified
          ? "border-color: var(--status-green-border); background: var(--status-green-tint);"
          : "border-color: var(--status-red-border); background: var(--status-red-tint);"}
      >
        <div class="flex items-center gap-2.5">
          {#if verifyResult.verified}
            <ShieldCheck size={18} strokeWidth={1.75} style="color: var(--status-green);" />
          {:else}
            <ShieldAlert size={18} strokeWidth={1.75} style="color: var(--status-red);" />
          {/if}
          <div class="flex flex-col">
            <span
              class="text-[13px] font-medium"
              style={verifyResult.verified
                ? "color: var(--status-green);"
                : "color: var(--status-red);"}
            >
              {verifyResult.verified
                ? `Verified — ${verifyResult.model_label}`
                : `Mismatch — snapshot was edited or receipt code does not match`}
            </span>
            <span class="mono-telemetry text-[11px] text-[var(--text-secondary)]">
              Computed: {verifyResult.computed_code}
              {#if verifyResult.embedded_code}
                · Embedded: {verifyResult.embedded_code}
              {/if}
            </span>
          </div>
        </div>
      </div>
    {/if}
  </section>

  <!-- Opt-In Local Inspection Log & Inventory CSV -->
  <section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-col">
        <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
          Saved inspection log (opt-in)
        </h2>
        <span class="text-[12px] text-[var(--text-muted)]">
          Nothing is written to disk unless you click Save. Export all saved laptops to a single CSV spreadsheet.
        </span>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          disabled={savingLog}
          onclick={handleSaveToLog}
          class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-3.5 text-[13px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:opacity-50"
        >
          <BookmarkPlus size={15} strokeWidth={1.5} />
          <span>{savingLog ? "Saving…" : "Save current scan"}</span>
        </button>

        <button
          type="button"
          disabled={historyEntries.length === 0}
          onclick={handleExportCsv}
          class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)] disabled:cursor-not-allowed disabled:opacity-40"
        >
          <Download size={15} strokeWidth={1.5} />
          <span>Export CSV ({historyEntries.length})</span>
        </button>
      </div>
    </div>

    {#if historyEntries.length === 0}
      <p class="text-[13px] text-[var(--text-muted)]">
        No saved snapshots yet. Click “Save current scan” to start building an offline inventory log.
      </p>
    {:else}
      <div class="overflow-x-auto rounded-lg border border-[var(--border-hairline)]">
        <table class="w-full border-collapse text-left text-[13px]">
          <thead>
            <tr class="border-b border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[12px] text-[var(--text-muted)]">
              <th class="px-4 py-2 font-medium">Model</th>
              <th class="px-4 py-2 font-medium">Score</th>
              <th class="px-4 py-2 font-medium">Receipt</th>
              <th class="px-4 py-2 text-right font-medium">Actions</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-[var(--border-hairline)]">
            {#each historyEntries as entry (entry.filename)}
              <tr class="hover:bg-[var(--bg-raised)]/30">
                <td class="px-4 py-2.5 font-medium text-[var(--text-primary)]">{entry.model_label}</td>
                <td
                  class="tabular-nums px-4 py-2.5 font-medium"
                  style="color: {zoneColor(entry.zone)};"
                >
                  {entry.score} / 100
                </td>
                <td class="mono-telemetry px-4 py-2.5 text-[12px] text-[var(--text-secondary)]">
                  {entry.receipt_code ?? "—"}
                </td>
                <td class="px-4 py-2.5 text-right">
                  <div class="inline-flex items-center gap-2">
                    <button
                      type="button"
                      onclick={() => handleCompareHistory(entry)}
                      class="pressable h-7 cursor-pointer rounded-md border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2.5 text-[12px] text-[var(--text-primary)] hover:border-[var(--border-strong)]"
                    >
                      Compare
                    </button>
                    <button
                      type="button"
                      onclick={() => handleDeleteHistory(entry)}
                      aria-label={`Delete ${entry.model_label}`}
                      class="pressable inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-hairline)] text-[var(--text-muted)] hover:text-[var(--status-red)]"
                    >
                      <Trash2 size={13} strokeWidth={1.5} />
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
