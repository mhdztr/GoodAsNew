<script lang="ts">
  import { onDestroy } from "svelte";
  import { BatteryCharging, Play, Square } from "lucide-svelte";
  import { getPowerTestStatus, startPowerTest, stopPowerTest } from "../api";
  import type { PowerDrainResult, PowerTestStatus } from "../types";

  interface Props {
    savedResult: PowerDrainResult | null;
    onSaveResult: (result: PowerDrainResult) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { savedResult, onSaveResult, onNotify }: Props = $props();

  let status = $state<PowerTestStatus>({
    running: false,
    elapsed_secs: 0,
    duration_secs: 60,
    samples: [],
    summary: null,
  });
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
      const next = await getPowerTestStatus();
      const wasRunning = status.running;
      status = next;
      if (!next.running) {
        clearPoller();
        if (wasRunning && next.summary) {
          onSaveResult(next.summary);
          onNotify("Power drain test saved to checklist", true);
        }
      }
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
      clearPoller();
    }
  }

  async function handleStart(durationSecs: number) {
    errorMsg = null;
    try {
      await startPowerTest(durationSecs);
      status = {
        running: true,
        elapsed_secs: 0,
        duration_secs: durationSecs,
        samples: [],
        summary: null,
      };
      clearPoller();
      await pollOnce();
      pollTimer = setInterval(pollOnce, 1000);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleStop() {
    clearPoller();
    await stopPowerTest().catch(() => {});
    const finalStatus = await getPowerTestStatus().catch(() => status);
    status = { ...finalStatus, running: false };
    if (finalStatus.summary) {
      onSaveResult(finalStatus.summary);
      onNotify("Power drain test stopped and saved");
    }
  }

  onDestroy(() => {
    clearPoller();
    if (status.running) {
      void stopPowerTest();
    }
  });

  const latest = $derived(
    status.samples.length > 0 ? status.samples[status.samples.length - 1] : null,
  );
  const displaySummary = $derived(status.summary ?? savedResult);
  const autoAssessment = $derived.by(() => {
    const s = displaySummary;
    if (!s || status.running) return null;
    if (
      s.charging_confirmed !== true &&
      s.duration_secs >= 20 &&
      s.start_charge_pct !== null &&
      s.end_charge_pct !== null &&
      s.start_charge_pct - s.end_charge_pct >= 5
    ) {
      return { ok: false, label: "Rapid drain" };
    }
    if (s.charging_confirmed === true) {
      return { ok: true, label: s.charger_negotiated_w ? `${s.charger_negotiated_w}W verified` : "Charging verified" };
    }
    return { ok: true, label: "Stable discharge" };
  });

  // Smooth Catmull-Rom Bezier path for live wattage draw (zero <circle> dots)
  const chartPath = $derived.by(() => {
    const pts = status.samples
      .filter((s) => s.power_draw_mw !== null)
      .map((s) => ({ x: s.sec, w: Math.abs(s.power_draw_mw ?? 0) / 1000 }));
    if (pts.length < 2) return null;

    const maxW = Math.max(25, ...pts.map((p) => p.w) ) * 1.15;
    const dur = Math.max(1, status.duration_secs);
    const W = 360;
    const H = 84;
    const coords = pts.map((p) => ({
      x: (p.x / dur) * W,
      y: H - 6 - (p.w / maxW) * (H - 14),
    }));

    let d = `M ${coords[0].x.toFixed(1)} ${coords[0].y.toFixed(1)}`;
    for (let i = 0; i < coords.length - 1; i++) {
      const p0 = coords[Math.max(0, i - 1)];
      const p1 = coords[i];
      const p2 = coords[i + 1];
      const p3 = coords[Math.min(coords.length - 1, i + 2)];
      const cp1x = p1.x + (p2.x - p0.x) / 6;
      const cp1y = p1.y + (p2.y - p0.y) / 6;
      const cp2x = p2.x - (p3.x - p1.x) / 6;
      const cp2y = p2.y - (p3.y - p1.y) / 6;
      d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
    }
    return d;
  });
</script>

<section class="surface-lit flex flex-col gap-4 rounded-xl p-6">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <BatteryCharging size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Battery drain &amp; charger check
      </h2>
      {#if autoAssessment}
        <span
          class="mono-telemetry rounded border px-2 py-0.5 text-[11px]"
          style={autoAssessment.ok
            ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
            : "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"}
        >
          {autoAssessment.label}
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-2">
      {#if status.running}
        <span class="tabular-nums text-[12px] text-[var(--text-secondary)]">
          {status.elapsed_secs}s / {status.duration_secs}s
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
      {:else}
        <button
          type="button"
          onclick={() => handleStart(30)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-[12px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
        >
          <Play size={12} strokeWidth={1.75} />
          <span>30s quick</span>
        </button>
        <button
          type="button"
          onclick={() => handleStart(60)}
          class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg bg-[var(--accent-btn-bg)] px-3 text-[12px] font-medium text-[var(--accent-btn-fg)] hover:opacity-90"
        >
          <Play size={12} strokeWidth={1.75} />
          <span>60s test</span>
        </button>
      {/if}
    </div>
  </div>

  <p class="text-[13px] text-[var(--text-secondary)]">
    Samples live wattage, voltage sag, and USB-C PD charger negotiation once per second. Unplug to spot rapid drain, or plug in to verify charging wattage.
  </p>

  {#if errorMsg}
    <p class="text-[12px]" style="color: var(--status-red);">{errorMsg}</p>
  {/if}

  <!-- Live Telemetry Strip -->
  <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Charge</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {#if latest?.charge_percent !== null && latest?.charge_percent !== undefined}
          {latest.charge_percent.toFixed(0)}%
        {:else if displaySummary?.start_charge_pct !== null && displaySummary?.end_charge_pct !== null && displaySummary?.start_charge_pct !== undefined && displaySummary?.end_charge_pct !== undefined}
          {displaySummary.start_charge_pct.toFixed(0)}% → {displaySummary.end_charge_pct.toFixed(0)}%
        {:else}
          —
        {/if}
      </p>
    </div>

    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Power draw</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {#if latest?.power_draw_mw !== null && latest?.power_draw_mw !== undefined}
          {(Math.abs(latest.power_draw_mw) / 1000).toFixed(1)} W
        {:else if displaySummary?.max_draw_mw !== null && displaySummary?.max_draw_mw !== undefined}
          {(Math.abs(displaySummary.max_draw_mw) / 1000).toFixed(1)} W peak
        {:else}
          —
        {/if}
      </p>
    </div>

    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Min voltage</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {#if latest?.voltage_mv}
          {(latest.voltage_mv / 1000).toFixed(2)} V
        {:else if displaySummary?.min_voltage_mv}
          {(displaySummary.min_voltage_mv / 1000).toFixed(2)} V
        {:else}
          —
        {/if}
      </p>
    </div>

    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Charger</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {#if latest?.charger_watts}
          {latest.charger_watts} W PD
        {:else if displaySummary?.charger_negotiated_w}
          {displaySummary.charger_negotiated_w} W PD
        {:else if latest?.is_charging || displaySummary?.charging_confirmed}
          Charging
        {:else}
          Battery
        {/if}
      </p>
    </div>
  </div>

  {#if chartPath}
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <svg viewBox="0 0 360 84" class="h-20 w-full" aria-label="Live power draw curve">
        <path
          d={chartPath}
          fill="none"
          stroke="var(--status-green)"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </div>
  {/if}
</section>
