<script lang="ts">
  import { Check, ChevronDown } from "lucide-svelte";
  import type { FixtureMeta } from "../types";

  interface Props {
    source: string;
    fixtures: FixtureMeta[];
    onSelect: (nextSource: string) => void;
  }

  let { source, fixtures, onSelect }: Props = $props();

  let open = $state(false);

  const activeLabel = $derived.by(() => {
    if (source === "live") return "Live machine";
    return fixtures.find((f) => f.id === source)?.label ?? source;
  });

  function zoneColorFromHint(hint: string): string {
    if (hint.startsWith("Green")) return "var(--status-green)";
    if (hint.startsWith("Yellow")) return "var(--status-yellow)";
    if (hint.startsWith("Red")) return "var(--status-red)";
    return "var(--text-muted)";
  }

  function pick(nextSource: string) {
    open = false;
    if (nextSource !== source) {
      onSelect(nextSource);
    }
  }

  function handleWindowClick() {
    if (open) open = false;
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === "Escape" && open) {
      open = false;
    }
  }
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<div class="relative" onclick={(e) => e.stopPropagation()} role="presentation">
  <button
    type="button"
    onclick={() => (open = !open)}
    aria-haspopup="listbox"
    aria-expanded={open}
    class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3 text-[13px] font-medium text-[var(--text-primary)] hover:border-[var(--border-strong)]"
  >
    <span
      class="h-2 w-2 rounded-full"
      style="background: {source === 'live'
        ? 'var(--status-green)'
        : zoneColorFromHint(fixtures.find((f) => f.id === source)?.hint ?? '')};"
    ></span>
    <span class="max-w-[180px] truncate">{activeLabel}</span>
    <ChevronDown size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
  </button>

  {#if open}
    <div
      class="popover-surface absolute left-0 z-40 mt-2 flex w-80 flex-col gap-1 rounded-xl p-1"
      role="listbox"
      aria-label="Target machine source"
    >
      <button
        type="button"
        role="option"
        aria-selected={source === "live"}
        onclick={() => pick("live")}
        class="flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-3 py-2 text-left hover:bg-[var(--bg-raised)] {source ===
        'live'
          ? 'bg-[var(--bg-raised)]'
          : ''}"
      >
        <div class="flex items-center gap-2">
          <span class="h-2 w-2 shrink-0 rounded-full" style="background: var(--status-green);"></span>
          <div class="flex flex-col">
            <span class="text-[13px] font-medium text-[var(--text-primary)]">Live machine</span>
            <span class="text-[12px] text-[var(--text-muted)]">Inspect this host hardware</span>
          </div>
        </div>
        {#if source === "live"}
          <Check size={16} strokeWidth={1.5} class="shrink-0 text-[var(--text-primary)]" />
        {/if}
      </button>

      {#if fixtures.length > 0}
        <div class="my-1 border-t border-[var(--border-hairline)]"></div>
        <span class="px-3 py-1 text-[11px] font-medium text-[var(--text-muted)]">
          Sample laptops
        </span>
        {#each fixtures as fx (fx.id)}
          {@const selected = source === fx.id}
          <button
            type="button"
            role="option"
            aria-selected={selected}
            onclick={() => pick(fx.id)}
            class="flex w-full cursor-pointer items-center justify-between gap-2 rounded-lg px-3 py-2 text-left hover:bg-[var(--bg-raised)] {selected
              ? 'bg-[var(--bg-raised)]'
              : ''}"
          >
            <div class="flex min-w-0 items-center gap-2">
              <span
                class="h-2 w-2 shrink-0 rounded-full"
                style="background: {zoneColorFromHint(fx.hint)};"
              ></span>
              <div class="flex min-w-0 flex-col">
                <span class="truncate text-[13px] font-medium text-[var(--text-primary)]">
                  {fx.label}
                </span>
                <span class="truncate text-[12px] text-[var(--text-muted)]">{fx.hint}</span>
              </div>
            </div>
            {#if selected}
              <Check size={16} strokeWidth={1.5} class="shrink-0 text-[var(--text-primary)]" />
            {/if}
          </button>
        {/each}
      {/if}
    </div>
  {/if}
</div>
