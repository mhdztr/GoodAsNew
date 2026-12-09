<script lang="ts">
  import { onDestroy, onMount } from "svelte";

  interface Props {
    onFinish: (passed: boolean | null) => void;
  }

  let { onFinish }: Props = $props();

  interface Pattern {
    name: string;
    hint: string;
    bg?: string;
    bars?: string[];
  }

  const PATTERNS: Pattern[] = [
    { name: "Pure black", hint: "Check for backlight bleed and stuck bright pixels", bg: "#000000" },
    { name: "Pure white", hint: "Check for dead dark pixels, dust, and yellowing", bg: "#FFFFFF" },
    { name: "Pure red", hint: "Check red sub-pixels across the panel", bg: "#FF0000" },
    { name: "Pure green", hint: "Check green sub-pixels across the panel", bg: "#00FF00" },
    { name: "Pure blue", hint: "Check blue sub-pixels across the panel", bg: "#0000FF" },
    { name: "50% gray", hint: "Check OLED burn-in, banding, and IPS uniformity", bg: "#808080" },
    {
      name: "8-step grayscale",
      hint: "Check contrast clipping and dark/bright step separation",
      bars: [
        "#000000",
        "#242424",
        "#484848",
        "#6D6D6D",
        "#919191",
        "#B6B6B6",
        "#DADADA",
        "#FFFFFF",
      ],
    },
  ];

  let idx = $state(0);
  let showHud = $state(true);
  let hudTimer: ReturnType<typeof setTimeout> | null = null;
  let overlayEl = $state<HTMLDivElement | null>(null);

  const current = $derived(PATTERNS[idx]);

  function bumpHud() {
    showHud = true;
    if (hudTimer) clearTimeout(hudTimer);
    hudTimer = setTimeout(() => {
      showHud = false;
    }, 3200);
  }

  function nextPattern() {
    idx = (idx + 1) % PATTERNS.length;
    bumpHud();
  }

  function prevPattern() {
    idx = (idx - 1 + PATTERNS.length) % PATTERNS.length;
    bumpHud();
  }

  function exitOverlay(passed: boolean | null) {
    if (document.fullscreenElement) {
      void document.exitFullscreen().catch(() => {});
    }
    onFinish(passed);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      exitOverlay(null);
    } else if (e.key === "ArrowRight" || e.key === " ") {
      e.preventDefault();
      nextPattern();
    } else if (e.key === "ArrowLeft") {
      e.preventDefault();
      prevPattern();
    }
  }

  onMount(() => {
    bumpHud();
    if (overlayEl && overlayEl.requestFullscreen) {
      void overlayEl.requestFullscreen().catch(() => {});
    }
  });

  onDestroy(() => {
    if (hudTimer) clearTimeout(hudTimer);
    if (document.fullscreenElement) {
      void document.exitFullscreen().catch(() => {});
    }
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  bind:this={overlayEl}
  class="fixed inset-0 z-50 cursor-pointer select-none"
  style={current.bg ? `background: ${current.bg};` : "background: #000000;"}
  role="button"
  tabindex="0"
  aria-label="Cycle display inspection pattern"
  onclick={nextPattern}
  onkeydown={(e) => {
    if (e.key === "Enter") nextPattern();
  }}
  onmousemove={bumpHud}
>
  {#if current.bars}
    <div class="grid h-full w-full grid-cols-8">
      {#each current.bars as color, i (i)}
        <div style="background: {color};"></div>
      {/each}
    </div>
  {/if}

  {#if showHud}
    <div
      class="fixed bottom-6 left-1/2 flex -translate-x-1/2 flex-wrap items-center gap-3 rounded-xl border border-white/15 bg-[#111214]/90 px-4 py-2.5 text-xs text-[#F4F4F5]"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
      role="toolbar"
      tabindex="-1"
    >
      <span class="mono-telemetry font-medium">
        {idx + 1}/{PATTERNS.length} · {current.name}
      </span>
      <span class="hidden text-[#A1A1AA] sm:inline">{current.hint}</span>
      <span class="mono-telemetry text-[#71717A]">Click / Space next · Esc exit</span>
      <div class="flex items-center gap-1.5">
        <button
          type="button"
          onclick={() => exitOverlay(true)}
          class="cursor-pointer rounded-md bg-[#22C55E] px-2.5 py-1 text-[11px] font-semibold text-[#111214]"
        >
          Mark pass
        </button>
        <button
          type="button"
          onclick={() => exitOverlay(false)}
          class="cursor-pointer rounded-md bg-[#EF4444] px-2.5 py-1 text-[11px] font-semibold text-white"
        >
          Mark issue
        </button>
        <button
          type="button"
          onclick={() => exitOverlay(null)}
          class="cursor-pointer rounded-md border border-white/20 px-2 py-1 text-[11px] text-[#F4F4F5]"
        >
          Close
        </button>
      </div>
    </div>
  {/if}
</div>
