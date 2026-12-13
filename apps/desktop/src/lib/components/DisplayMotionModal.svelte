<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { X } from "lucide-svelte";

  interface Props {
    onFinish: (measuredHz: number | null) => void;
  }

  let { onFinish }: Props = $props();

  let measuredHz = $state<number | null>(null);
  let jitterMs = $state<number | null>(null);
  let barPos = $state(0);
  let rafId = 0;

  onMount(() => {
    const deltas: number[] = [];
    let lastTs = performance.now();
    let lastReport = lastTs;

    const frame = (now: number) => {
      const dt = now - lastTs;
      lastTs = now;
      if (dt > 1 && dt < 120) {
        deltas.push(dt);
        if (deltas.length > 90) deltas.shift();
      }

      barPos = ((now * 0.45) % 100);

      if (now - lastReport >= 250 && deltas.length >= 12) {
        lastReport = now;
        const avg = deltas.reduce((a, b) => a + b, 0) / deltas.length;
        const variance = deltas.reduce((a, b) => a + Math.pow(b - avg, 2), 0) / deltas.length;
        measuredHz = Number((1000 / avg).toFixed(1));
        jitterMs = Number(Math.sqrt(variance).toFixed(2));
      }

      rafId = requestAnimationFrame(frame);
    };

    rafId = requestAnimationFrame(frame);
  });

  onDestroy(() => {
    if (rafId) cancelAnimationFrame(rafId);
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      onFinish(measuredHz);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="fixed inset-0 z-50 flex flex-col justify-between bg-[#09090b] p-6 text-[#f4f4f6]"
  role="dialog"
  aria-modal="true"
  aria-label="Display refresh rate and motion check"
>
  <header class="flex items-center justify-between gap-4">
    <div class="flex flex-col gap-0.5">
      <h2 class="text-[16px] font-medium">Display refresh rate &amp; motion check</h2>
      <p class="text-[13px] text-[#9a9aa6]">
        Watch the moving vertical bars for tearing, ghosting, or frame skips. Press Escape or Save to record.
      </p>
    </div>

    <div class="flex items-center gap-3">
      <div class="rounded-lg border border-white/15 bg-white/5 px-3.5 py-2 text-right">
        <span class="block text-[11px] text-[#9a9aa6]">Measured refresh</span>
        <span class="tabular-nums text-[20px] font-medium text-[#22c55e]">
          {measuredHz !== null ? `${measuredHz} Hz` : "Measuring…"}
        </span>
      </div>

      <div class="rounded-lg border border-white/15 bg-white/5 px-3.5 py-2 text-right">
        <span class="block text-[11px] text-[#9a9aa6]">Frame jitter</span>
        <span class="tabular-nums text-[20px] font-medium">
          {jitterMs !== null ? `${jitterMs} ms` : "—"}
        </span>
      </div>

      <button
        type="button"
        onclick={() => onFinish(measuredHz)}
        class="pressable inline-flex h-10 cursor-pointer items-center gap-2 rounded-lg bg-white px-4 text-[13px] font-medium text-black hover:opacity-90"
      >
        <span>Save &amp; close</span>
        <X size={15} strokeWidth={1.75} />
      </button>
    </div>
  </header>

  <!-- High-contrast dual-speed motion tracks -->
  <div class="flex flex-1 flex-col justify-center gap-8 py-8">
    <div class="relative h-28 w-full overflow-hidden rounded-xl border border-white/15 bg-[#121216]">
      <div
        class="absolute top-0 bottom-0 w-16 bg-white"
        style="left: calc({barPos}% - 32px);"
      ></div>
      <div
        class="absolute top-0 bottom-0 w-16 bg-[#22c55e]"
        style="left: calc({(barPos + 50) % 100}% - 32px);"
      ></div>
    </div>

    <div class="relative h-28 w-full overflow-hidden rounded-xl border border-white/15 bg-[#18181d]">
      <div
        class="absolute top-0 bottom-0 w-8 bg-[#f4f4f6]"
        style="left: calc({(barPos * 1.5) % 100}% - 16px);"
      ></div>
      <div
        class="absolute top-0 bottom-0 w-8 bg-[#eab308]"
        style="left: calc({(barPos * 1.5 + 33) % 100}% - 16px);"
      ></div>
      <div
        class="absolute top-0 bottom-0 w-8 bg-[#ef4444]"
        style="left: calc({(barPos * 1.5 + 66) % 100}% - 16px);"
      ></div>
    </div>
  </div>

  <footer class="flex items-center justify-between text-[12px] text-[#9a9aa6]">
    <span>High-refresh panels (120 Hz / 144 Hz / 240 Hz) should report within ~2 Hz of EDID spec.</span>
    <span class="mono-telemetry">ESC to close</span>
  </footer>
</div>
