<script lang="ts">
  import { CheckCircle2, RotateCcw, X } from "lucide-svelte";

  interface Props {
    onFinish: (passed: boolean | null) => void;
  }

  let { onFinish }: Props = $props();

  const COLS = 12;
  const ROWS = 8;
  const TOTAL = COLS * ROWS;

  let hitCells = $state<boolean[]>(Array(TOTAL).fill(false));
  let isDown = $state(false);
  let lastPointerType = $state<string>("—");

  const hitCount = $derived(hitCells.filter(Boolean).length);

  function markIndex(idx: number, pointerType: string) {
    lastPointerType = pointerType || "pointer";
    if (!hitCells[idx]) {
      const next = [...hitCells];
      next[idx] = true;
      hitCells = next;
    }
  }

  function handlePointerMove(e: PointerEvent) {
    if (!isDown) return;
    const el = document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null;
    const idxAttr = el?.dataset?.cellIndex;
    if (idxAttr !== undefined) {
      markIndex(Number(idxAttr), e.pointerType);
    }
  }

  function resetGrid() {
    hitCells = Array(TOTAL).fill(false);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      onFinish(null);
    }
  }
</script>

<svelte:window
  onkeydown={handleKeydown}
  onpointerup={() => (isDown = false)}
  onpointercancel={() => (isDown = false)}
/>

<div
  class="fixed inset-0 z-50 flex flex-col bg-[#09090b] p-5 text-[#f4f4f6] select-none"
  style="touch-action: none;"
  role="dialog"
  aria-modal="true"
  aria-label="Touchscreen digitizer grid test"
  tabindex="-1"
  onpointermove={handlePointerMove}
>
  <header class="mb-4 flex flex-wrap items-center justify-between gap-3">
    <div class="flex flex-col">
      <h2 class="text-[16px] font-medium">Touchscreen &amp; stylus digitizer test</h2>
      <p class="text-[12px] text-[#9a9aa6]">
        Drag across all edges and diagonals to spot dead horizontal or vertical bands · Input: {lastPointerType}
      </p>
    </div>

    <div class="flex items-center gap-2">
      <span class="tabular-nums rounded-md border border-white/15 bg-white/5 px-3 py-1.5 text-[13px]">
        {hitCount} / {TOTAL} zones
      </span>

      <button
        type="button"
        onclick={resetGrid}
        class="pressable inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg border border-white/15 bg-white/5 px-3 text-[13px] hover:bg-white/10"
      >
        <RotateCcw size={14} strokeWidth={1.5} />
        <span>Clear</span>
      </button>

      <button
        type="button"
        onclick={() => onFinish(true)}
        class="pressable inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg bg-[#22c55e] px-3.5 text-[13px] font-medium text-black hover:opacity-90"
      >
        <CheckCircle2 size={14} strokeWidth={1.75} />
        <span>Pass</span>
      </button>

      <button
        type="button"
        onclick={() => onFinish(false)}
        class="pressable inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg border border-[#ef4444]/40 bg-[#ef4444]/15 px-3.5 text-[13px] font-medium text-[#ef4444]"
      >
        <span>Dead zone</span>
      </button>

      <button
        type="button"
        onclick={() => onFinish(null)}
        aria-label="Cancel"
        class="pressable inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-white/15 bg-white/5 hover:bg-white/10"
      >
        <X size={15} strokeWidth={1.5} />
      </button>
    </div>
  </header>

  <div
    class="grid flex-1 gap-1"
    style="grid-template-columns: repeat({COLS}, minmax(0, 1fr)); grid-template-rows: repeat({ROWS}, minmax(0, 1fr));"
  >
    {#each hitCells as active, idx (idx)}
      <button
        type="button"
        aria-label={`Zone ${idx + 1}`}
        data-cell-index={idx}
        onpointerdown={(e) => {
          isDown = true;
          markIndex(idx, e.pointerType);
        }}
        class="rounded border transition-colors duration-75 {active
          ? 'border-[#22c55e] bg-[#22c55e]/35'
          : 'border-white/10 bg-white/[0.03]'}"
      ></button>
    {/each}
  </div>
</div>
