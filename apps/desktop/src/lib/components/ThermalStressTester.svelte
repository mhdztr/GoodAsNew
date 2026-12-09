<script lang="ts">
  import { onDestroy } from "svelte";
  import { Flame, Play, Square } from "lucide-svelte";
  import { getStressStatus, startStressBurst, stopStressBurst } from "../api";
  import type { StressStatus } from "../types";

  let status = $state<StressStatus>({
    running: false,
    elapsed_secs: 0,
    duration_secs: 20,
    samples: [],
  });
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  let errorMsg = $state<string | null>(null);

  const temps = $derived(
    status.samples
      .map((s) => s.cpu_temp_c)
      .filter((t): t is number => t !== null && t !== undefined),
  );
  const peakTemp = $derived(temps.length > 0 ? Math.max(...temps) : null);
  const latestTemp = $derived(temps.length > 0 ? temps[temps.length - 1] : null);

  const fans = $derived(
    status.samples
      .map((s) => s.max_fan_rpm)
      .filter((r): r is number => r !== null && r !== undefined),
  );
  const peakFan = $derived(fans.length > 0 ? Math.max(...fans) : null);

  const polylinePoints = $derived.by(() => {
    const pts = status.samples.filter((s) => s.cpu_temp_c !== null);
    if (pts.length < 2) return "";
    const maxSec = Math.max(status.duration_secs, 20);
    const minT = 30;
    const maxT = 105;
    return pts
      .map((s) => {
        const x = (s.sec / maxSec) * 300;
        const clamped = Math.max(minT, Math.min(maxT, s.cpu_temp_c ?? minT));
        const y = 74 - ((clamped - minT) / (maxT - minT)) * 66;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(" ");
  });

  async function startTest() {
    errorMsg = null;
    try {
      await startStressBurst(20);
      status = await getStressStatus();
      if (pollTimer) clearInterval(pollTimer);
      pollTimer = setInterval(async () => {
        try {
          status = await getStressStatus();
          if (!status.running && pollTimer) {
            clearInterval(pollTimer);
            pollTimer = null;
          }
        } catch {
          if (pollTimer) {
            clearInterval(pollTimer);
            pollTimer = null;
          }
        }
      }, 900);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    }
  }

  async function stopTest() {
    if (pollTimer) {
      clearInterval(pollTimer);
      pollTimer = null;
    }
    await stopStressBurst().catch(() => {});
    status = await getStressStatus().catch(() => ({ ...status, running: false }));
  }

  onDestroy(() => {
    if (pollTimer) clearInterval(pollTimer);
    if (status.running) {
      void stopStressBurst().catch(() => {});
    }
  });
</script>

<section
  class="flex flex-col justify-between gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
>
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <Flame size={16} strokeWidth={1.5} class="text-[var(--text-secondary)]" />
      <h3 class="text-sm font-semibold text-[var(--text-primary)]">
        20-second thermal &amp; fan check
      </h3>
    </div>

    {#if status.running}
      <button
        type="button"
        onclick={stopTest}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-2.5 text-xs font-medium text-[var(--status-red)]"
      >
        <Square size={12} strokeWidth={1.5} />
        <span>Stop ({status.elapsed_secs}s / {status.duration_secs}s)</span>
      </button>
    {:else}
      <button
        type="button"
        onclick={startTest}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md bg-[var(--accent-btn-bg)] px-2.5 text-xs font-medium text-[var(--accent-btn-fg)]"
      >
        <Play size={12} strokeWidth={1.5} />
        <span>Run 20s burst</span>
      </button>
    {/if}
  </div>

  <p class="text-xs text-[var(--text-secondary)]">
    Loads CPU cores briefly so you can listen for fan rattle and confirm temperatures do not spike
    to 99°C immediately.
  </p>

  <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3">
    <svg viewBox="0 0 300 80" class="h-20 w-full overflow-visible" aria-label="CPU temperature curve">
      <line x1="0" y1="20" x2="300" y2="20" stroke="var(--border-hairline)" stroke-width="1" />
      <line x1="0" y1="50" x2="300" y2="50" stroke="var(--border-hairline)" stroke-width="1" />
      {#if polylinePoints}
        <polyline
          fill="none"
          stroke={peakTemp !== null && peakTemp >= 92 ? "var(--status-red)" : "var(--status-green)"}
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          points={polylinePoints}
        />
      {:else}
        <text
          x="150"
          y="44"
          text-anchor="middle"
          fill="var(--text-muted)"
          font-size="11"
          font-family="ui-monospace, monospace"
        >
          {status.running ? "Sampling sensors..." : "Start 20s burst to plot temperature"}
        </text>
      {/if}
    </svg>
  </div>

  <div class="mono-telemetry flex flex-wrap justify-between gap-2 text-xs text-[var(--text-secondary)]">
    <span>Latest: {latestTemp !== null ? `${latestTemp.toFixed(1)}°C` : "—"}</span>
    <span>Peak: {peakTemp !== null ? `${peakTemp.toFixed(1)}°C` : "—"}</span>
    <span>Max fan: {peakFan !== null ? `${peakFan} RPM` : "—"}</span>
  </div>

  {#if errorMsg}
    <p class="text-xs" style="color: var(--status-red);">{errorMsg}</p>
  {/if}
</section>
