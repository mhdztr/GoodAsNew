<script lang="ts">
  import { onDestroy } from "svelte";
  import { Play, Square } from "lucide-svelte";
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

  const polylinePoints = $derived(
    plotCoords.length >= 2
      ? plotCoords.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(" ")
      : "",
  );
  const lastPoint = $derived(
    plotCoords.length > 0 ? plotCoords[plotCoords.length - 1] : null,
  );

  const curveColor = $derived(
    peakTemp !== null && peakTemp >= 92 ? "var(--status-red)" : "var(--status-green)",
  );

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

<section class="bench-plate flex flex-col justify-between gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
      20-second thermal &amp; fan check
    </h2>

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
        onclick={startTest}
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
      {#each [40, 70, 100] as tempMark (tempMark)}
        {@const yPos = (96 - ((tempMark - 30) / 75) * 84).toFixed(1)}
        <line x1="36" y1={yPos} x2="352" y2={yPos} stroke="var(--border-hairline)" stroke-width="1" />
        <text
          x="30"
          y={Number(yPos) + 3}
          text-anchor="end"
          fill="var(--text-muted)"
          font-size="10"
          font-family="IBM Plex Mono, ui-monospace, monospace"
        >
          {tempMark}°
        </text>
      {/each}

      {#if polylinePoints}
        <polyline
          fill="none"
          stroke={curveColor}
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          points={polylinePoints}
        />
        {#if lastPoint}
          <circle cx={lastPoint.x} cy={lastPoint.y} r="3.5" fill={curveColor} />
        {/if}
      {:else}
        <text
          x="194"
          y="56"
          text-anchor="middle"
          fill="var(--text-muted)"
          font-size="12"
          font-family="IBM Plex Mono, ui-monospace, monospace"
        >
          {status.running ? "Sampling sensors" : "Start 20s burst to plot"}
        </text>
      {/if}
    </svg>
  </div>

  <div class="mono-telemetry flex flex-wrap justify-between gap-2 text-[12px] text-[var(--text-secondary)]">
    <span>Latest {latestTemp !== null ? `${latestTemp.toFixed(1)}°C` : "—"}</span>
    <span>Peak {peakTemp !== null ? `${peakTemp.toFixed(1)}°C` : "—"}</span>
    <span>Max fan {peakFan !== null ? `${peakFan} RPM` : "—"}</span>
  </div>

  {#if errorMsg}
    <p class="text-[13px]" style="color: var(--status-red);">{errorMsg}</p>
  {/if}
</section>
