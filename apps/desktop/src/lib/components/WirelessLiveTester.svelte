<script lang="ts">
  import { Play, Wifi } from "lucide-svelte";
  import { probeWirelessLive } from "../api";
  import type { WirelessCheckResult } from "../types";

  interface Props {
    savedResult: WirelessCheckResult | null;
    onSaveResult: (result: WirelessCheckResult) => void;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { savedResult, onSaveResult, onNotify }: Props = $props();

  let running = $state(false);
  let latest = $state<WirelessCheckResult | null>(null);
  let errorMsg = $state<string | null>(null);

  const displayResult = $derived(latest ?? savedResult);

  export async function runWirelessCheck(): Promise<WirelessCheckResult | null> {
    if (running) return null;
    running = true;
    errorMsg = null;
    try {
      const res = await probeWirelessLive();
      latest = res;
      onSaveResult(res);
      onNotify(
        res.passed
          ? "Wi-Fi antenna and Bluetooth radios healthy"
          : "Wireless check flagged weak signal or radio fault",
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
      <Wifi size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <h2 class="text-[14px] font-medium text-[var(--text-primary)]">
        Wireless antenna &amp; Bluetooth check
      </h2>
      {#if displayResult && !running}
        <span
          class="mono-telemetry rounded border px-2 py-0.5 text-[11px]"
          style={displayResult.passed
            ? "border-color: var(--status-green-border); background: var(--status-green-tint); color: var(--status-green);"
            : "border-color: var(--status-yellow-border); background: var(--status-yellow-tint); color: var(--status-yellow);"}
        >
          {displayResult.passed ? "Healthy" : "Weak / check"}
        </span>
      {/if}
    </div>

    <button
      type="button"
      disabled={running}
      onclick={() => void runWirelessCheck()}
      class="pressable inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-3 text-[12px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)] disabled:opacity-50"
    >
      <Play size={12} strokeWidth={1.75} />
      <span>{running ? "Probing" : "Check radios"}</span>
    </button>
  </div>

  <p class="text-[13px] text-[var(--text-secondary)]">
    100% offline RF sanity check verifying live Wi-Fi RSSI signal strength, visible nearby networks, and Bluetooth controller health to catch detached antenna leads.
  </p>

  {#if errorMsg}
    <p class="text-[12px]" style="color: var(--status-red);">{errorMsg}</p>
  {/if}

  <div class="grid grid-cols-3 gap-3">
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Wi-Fi RSSI</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult?.wifi_rssi_dbm !== null && displayResult?.wifi_rssi_dbm !== undefined
          ? `${displayResult.wifi_rssi_dbm} dBm`
          : "—"}
      </p>
    </div>
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Nearby APs</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult?.visible_networks !== null && displayResult?.visible_networks !== undefined
          ? `${displayResult.visible_networks}`
          : "—"}
      </p>
    </div>
    <div class="rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2">
      <span class="text-[11px] text-[var(--text-muted)]">Bluetooth</span>
      <p class="tabular-nums text-[15px] font-medium text-[var(--text-primary)]">
        {displayResult?.bluetooth_healthy === true
          ? "Ready"
          : displayResult?.bluetooth_healthy === false
            ? "Fault"
            : "—"}
      </p>
    </div>
  </div>
</section>
