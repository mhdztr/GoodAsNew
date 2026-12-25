<script lang="ts">
  import { HardDrive, Play } from "lucide-svelte";
  import { runStorageBench } from "../api";
  import type { StorageBenchResult } from "../types";

  interface Props {
    savedResult: StorageBenchResult | null;
    onSaveResult: (result: StorageBenchResult) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { savedResult, onSaveResult, onNotify }: Props = $props();

  let running = $state(false);
  let latest = $state<StorageBenchResult | null>(null);
  let errorMsg = $state<string | null>(null);

  const displayResult = $derived(latest ?? savedResult);

  export async function runBench(): Promise<StorageBenchResult | null> {
    if (running) return null;
    running = true;
    errorMsg = null;
    try {
      const res = await runStorageBench();
      latest = res;
      onSaveResult(res);
      onNotify(
        res.passed
          ? `Storage bench passed (${res.seq_read_mb_s.toFixed(0)} MB/s read)`
          : `Storage bench flagged slow speed or stalls (${res.max_stall_ms.toFixed(0)} ms peak)`,
        res.passed,
      );
      return res;
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      running = false;
    }
  }
</script>

<section class="surface-lit flex flex-col justify-between gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <HardDrive size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Storage speed &amp; stall check
      </h2>
      {#if displayResult && !running}
        <span
          class="mono-telemetry rounded border px-2 py-0.5 text-[11px]"
          style={displayResult.passed
            ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
            : "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"}
        >
          {displayResult.passed ? "Passed" : "Slow / stalled"}
        </span>
      {/if}
    </div>

    <button
      type="button"
      disabled={running}
      onclick={() => void runBench()}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90 disabled:opacity-50"
    >
      <Play size={12} strokeWidth={1.75} />
      <span>{running ? "Testing 32 MiB" : "Run 32 MiB bench"}</span>
    </button>
  </div>

  <p class="text-[13px] text-[var(--text-secondary)]">
    Writes and reads an incompressible 32 MiB temp file plus 256 random 4K reads to spot counterfeit SSDs, collapsed QLC cache, or NAND stalls.
  </p>

  {#if errorMsg}
    <p class="text-[12px]" style="color: var(--status-red);">{errorMsg}</p>
  {/if}

  <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Seq read</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult ? `${displayResult.seq_read_mb_s.toFixed(0)} MB/s` : "—"}
      </p>
    </div>
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Seq write</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult ? `${displayResult.seq_write_mb_s.toFixed(0)} MB/s` : "—"}
      </p>
    </div>
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">4K random</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult ? `${displayResult.random_4k_avg_ms.toFixed(2)} ms` : "—"}
      </p>
    </div>
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Peak stall</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult ? `${displayResult.max_stall_ms.toFixed(1)} ms` : "—"}
      </p>
    </div>
  </div>
</section>
