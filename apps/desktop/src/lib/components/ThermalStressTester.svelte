<script lang="ts">
  import { onDestroy } from "svelte";
  import { Play, Square } from "lucide-svelte";
  import { getStressStatus, startStressBurst, stopStressBurst } from "../api";
  import type { StressStatus, ThermalStressResult } from "../types";

  interface Props {
    savedResult?: ThermalStressResult | null;
    onSaveResult?: (res: ThermalStressResult) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { savedResult = null, onSaveResult, onNotify }: Props = $props();

  let status = $state<StressStatus>({
    running: false,
    elapsed_secs: 0,
    duration_secs: 20,
    samples: [],
    summary: null,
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
  const startTemp = $derived(temps.length > 0 ? temps[0] : null);
  const deltaTemp = $derived(
    startTemp !== null && latestTemp !== null ? latestTemp - startTemp : null,
  );

  const fans = $derived(
    status.samples
      .map((s) => s.max_fan_rpm)
      .filter((r): r is number => r !== null && r !== undefined),
  );
  const peakFan = $derived(fans.length > 0 ? Math.max(...fans) : null);

  const plotCoords = $derived.by(() => {
    const pts = status.samples.filter((s) => s.cpu_temp_c !== null);
    if (pts.length === 0) return [];
    const maxSec = Math.max(status.duration_secs, 20);
    const minT = 30;
    const maxT = 105;
    return pts.map((s) => {
      const x = 36 + (s.sec / maxSec) * 316;
      const clamped = Math.max(minT, Math.min(maxT, s.cpu_temp_c ?? minT));
      const y = 96 - ((clamped - minT) / (maxT - minT)) * 84;
      return { x, y };
    });
  });

  // Smooth quadratic midpoint Bezier curve
  const smoothPath = $derived.by(() => {
    if (plotCoords.length < 2) return "";
    let d = `M ${plotCoords[0].x.toFixed(1)} ${plotCoords[0].y.toFixed(1)}`;
    for (let i = 1; i < plotCoords.length; i++) {
      const prev = plotCoords[i - 1];
      const curr = plotCoords[i];
      const midX = ((prev.x + curr.x) / 2).toFixed(1);
      const midY = ((prev.y + curr.y) / 2).toFixed(1);
      d += ` Q ${prev.x.toFixed(1)} ${prev.y.toFixed(1)}, ${midX} ${midY}`;
    }
    const last = plotCoords[plotCoords.length - 1];
    d += ` L ${last.x.toFixed(1)} ${last.y.toFixed(1)}`;
    return d;
  });

  const areaPath = $derived.by(() => {
    if (!smoothPath || plotCoords.length < 2) return "";
    const first = plotCoords[0];
    const last = plotCoords[plotCoords.length - 1];
    return `${smoothPath} L ${last.x.toFixed(1)} 96 L ${first.x.toFixed(1)} 96 Z`;
  });

  const curveColor = $derived(
    peakTemp !== null && peakTemp >= 92 ? "var(--status-red)" : "var(--status-green)",
  );

  const displaySummary = $derived(status.summary ?? savedResult);

  export async function runBurstAndWait(durationSecs = 15): Promise<ThermalStressResult | null> {
    await startTest(durationSecs);
    const deadline = performance.now() + (durationSecs + 6) * 1000;
    while (status.running && performance.now() < deadline) {
      await new Promise((r) => setTimeout(r, 350));
    }
    return status.summary ?? savedResult;
  }

  async function startTest(durationSecs = 20) {
    errorMsg = null;
    try {
      await startStressBurst(durationSecs);
      status = await getStressStatus();
      onNotify(`Started ${durationSecs}s thermal stress burst`);
      if (pollTimer) clearInterval(pollTimer);
      pollTimer = setInterval(async () => {
        try {
          const next = await getStressStatus();
          const finishedNow = status.running && !next.running;
          status = next;
          if (!next.running && pollTimer) {
            clearInterval(pollTimer);
            pollTimer = null;
            if (finishedNow) {
              if (next.summary) {
                onSaveResult?.(next.summary);
              }
              onNotify("Thermal stress burst completed", next.summary?.passed ?? true);
            }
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
    onNotify("Thermal burst stopped");
  }

  onDestroy(() => {
    if (pollTimer) clearInterval(pollTimer);
    if (status.running) {
      void stopStressBurst().catch(() => {});
    }
  });
</script>

<section class="surface-lit flex flex-col justify-between gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        20-second thermal &amp; fan check
      </h2>
      {#if displaySummary && !status.running}
        <span
          class="mono-telemetry rounded border px-2 py-0.5 text-[11px]"
          style={displaySummary.passed
            ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
            : "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"}
        >
          {displaySummary.passed ? "Passed" : displaySummary.throttled ? "Throttled" : "Warm peak"}
        </span>
      {/if}
    </div>

    {#if status.running}
      <button
        type="button"
        onclick={stopTest}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-3 text-[12px] font-medium text-[var(--status-red)]"
      >
        <Square size={16} strokeWidth={1.5} />
        <span>Stop ({status.elapsed_secs}s / {status.duration_secs}s)</span>
      </button>
    {:else}
      <button
        type="button"
        onclick={() => void startTest(20)}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)]"
      >
        <Play size={16} strokeWidth={1.5} />
        <span>Run 20s burst</span>
      </button>
    {/if}
  </div>

  <p class="text-[14px] leading-[1.5] text-[var(--text-secondary)]">
    Loads CPU cores briefly to expose fan bearing rattle or instant thermal throttling.
  </p>

  <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3">
    <svg viewBox="0 0 360 108" class="h-28 w-full" aria-label="CPU temperature curve">
      <defs>
        <linearGradient id="thermal-fill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color={curveColor} stop-opacity="0.18" />
          <stop offset="100%" stop-color={curveColor} stop-opacity="0" />
        </linearGradient>
      </defs>

      {#each [40, 70, 100] as tempMark (tempMark)}
        {@const yPos = (96 - ((tempMark - 30) / 75) * 84).toFixed(1)}
        <line x1="36" y1={yPos} x2="352" y2={yPos} stroke="var(--border-hairline)" stroke-width="1" />
        <text
          x="30"
          y={Number(yPos) + 3}
          text-anchor="end"
          fill="var(--text-muted)"
          font-size="10"
          font-family="JetBrains Mono, ui-monospace, monospace"
        >
          {tempMark}°
        </text>
      {/each}

      {#if smoothPath}
        <path d={areaPath} fill="url(#thermal-fill)" />
        <path
          d={smoothPath}
          fill="none"
          stroke={curveColor}
          stroke-width="2"
          stroke-linecap="round"
        />
      {:else}
        <text
          x="194"
          y="56"
          text-anchor="middle"
          fill="var(--text-muted)"
          font-size="12"
          font-family="DM Sans, sans-serif"
        >
          {status.running ? "Sampling sensors" : "Start 20s burst to plot"}
        </text>
      {/if}
    </svg>
  </div>

  <div class="mono-telemetry flex flex-wrap justify-between gap-2 text-[12px] text-[var(--text-secondary)]">
    <span>
      Latest {latestTemp !== null ? `${latestTemp.toFixed(1)}°C` : "—"}
      {#if deltaTemp !== null}
        ({deltaTemp >= 0 ? "+" : ""}{deltaTemp.toFixed(1)}°C)
      {/if}
    </span>
    <span>Peak {peakTemp !== null ? `${peakTemp.toFixed(1)}°C` : "—"}</span>
    <span>Max fan {peakFan !== null ? `${peakFan} RPM` : "—"}</span>
  </div>

  {#if errorMsg}
    <p class="text-[13px]" style="color: var(--status-red);">{errorMsg}</p>
  {/if}
</section>
