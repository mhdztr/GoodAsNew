<script lang="ts">
  import { onDestroy } from "svelte";
  import { Cpu, Play, Square } from "lucide-svelte";
  import { getRamSweepStatus, startRamSweep, stopRamSweep } from "../api";
  import type { RamSweepResult, RamSweepStatus } from "../types";

  interface Props {
    savedResult: RamSweepResult | null;
    onSaveResult: (result: RamSweepResult) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { savedResult, onSaveResult, onNotify }: Props = $props();

  let status = $state<RamSweepStatus>({
    running: false,
    pass: 0,
    total_passes: 3,
    progress_pct: 0,
    bytes_tested: 0,
    bit_errors: 0,
    result: null,
  });
  let sizeMib = $state(128);
  let errorMsg = $state<string | null>(null);
  let pollTimer: ReturnType<typeof setInterval> | null = null;

  function clearPoller() {
    if (pollTimer) {
      clearInterval(pollTimer);
      pollTimer = null;
    }
  }

  async function pollOnce() {
    try {
      const next = await getRamSweepStatus();
      const wasRunning = status.running;
      status = next;
      if (!next.running) {
        clearPoller();
        if (wasRunning && next.result) {
          onSaveResult(next.result);
          onNotify(
            next.result.bit_errors === 0
              ? `RAM sweep passed (${Math.round(next.result.bytes_tested / (1024 * 1024))} MiB, 0 errors)`
              : `RAM sweep found ${next.result.bit_errors} bit errors`,
            next.result.bit_errors === 0,
          );
        }
      }
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
      clearPoller();
    }
  }

  async function handleStart(overrideMib?: number) {
    errorMsg = null;
    const chosenMib = overrideMib ?? sizeMib;
    try {
      await startRamSweep(chosenMib);
      status = {
        running: true,
        pass: 1,
        total_passes: 3,
        progress_pct: 5,
        bytes_tested: chosenMib * 1024 * 1024,
        bit_errors: 0,
        result: null,
      };
      clearPoller();
      await pollOnce();
      pollTimer = setInterval(pollOnce, 250);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    }
  }

  export async function runSweepAndWait(overrideMib = 64): Promise<RamSweepResult | null> {
    await handleStart(overrideMib);
    const deadline = performance.now() + 25_000;
    while (status.running && performance.now() < deadline) {
      await new Promise((r) => setTimeout(r, 200));
    }
    return status.result ?? savedResult;
  }

  async function handleStop() {
    clearPoller();
    await stopRamSweep().catch(() => {});
    status = { ...status, running: false };
    onNotify("RAM sweep cancelled");
  }

  onDestroy(() => {
    clearPoller();
    if (status.running) {
      void stopRamSweep();
    }
  });

  const displayResult = $derived(status.result ?? savedResult);
</script>

<section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <Cpu size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        RAM integrity sweep (3-pass)
      </h2>
    </div>

    <div class="flex items-center gap-2">
      {#if !status.running}
        <select
          bind:value={sizeMib}
          aria-label="Memory buffer size"
          class="tabular-nums h-8 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2.5 text-[12px] text-[var(--text-primary)]"
        >
          <option value={64}>64 MiB</option>
          <option value={128}>128 MiB</option>
          <option value={256}>256 MiB</option>
        </select>

        <button
          type="button"
          onclick={() => void handleStart()}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Play size={12} strokeWidth={1.75} />
          <span>Run sweep</span>
        </button>
      {:else}
        <span class="tabular-nums text-[12px] text-[var(--text-secondary)]">
          Pass {status.pass} / {status.total_passes} · {status.progress_pct}%
        </span>
        <button
          type="button"
          onclick={handleStop}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-3 text-[12px] font-medium"
          style="color: var(--status-red);"
        >
          <Square size={12} strokeWidth={1.75} />
          <span>Stop</span>
        </button>
      {/if}
    </div>
  </div>

  <p class="text-[13px] text-[var(--text-secondary)]">
    Writes and verifies alternating 0xAA55, walking-ones, and SplitMix64 patterns to catch flaky SODIMM sticks or bad memory channels without rebooting.
  </p>

  {#if errorMsg}
    <p class="text-[12px]" style="color: var(--status-red);">{errorMsg}</p>
  {/if}

  {#if status.running}
    <div class="h-2 w-full overflow-hidden rounded bg-[var(--bg-canvas)]">
      <div
        class="h-full bg-[var(--status-green)] transition-all duration-200"
        style="width: {status.progress_pct}%;"
      ></div>
    </div>
  {:else if displayResult}
    <div
      class="flex flex-wrap items-center justify-between gap-2 rounded-lg border px-4 py-2.5 text-[13px]"
      style={displayResult.bit_errors === 0
        ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
        : "border-color: var(--status-red-border); background: var(--status-red-tint); color: var(--status-red);"}
    >
      <span class="font-medium">
        {displayResult.bit_errors === 0
          ? "Passed — 0 bit errors"
          : `Failed — ${displayResult.bit_errors} bit errors detected`}
      </span>
      <span class="tabular-nums text-[12px] opacity-85">
        {Math.round(displayResult.bytes_tested / (1024 * 1024))} MiB · {displayResult.passes_completed} passes · {displayResult.duration_ms} ms
      </span>
    </div>
  {/if}
</section>
