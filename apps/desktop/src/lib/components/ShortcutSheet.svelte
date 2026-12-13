<script lang="ts">
  import { X } from "lucide-svelte";

  interface Props {
    onClose: () => void;
  }

  let { onClose }: Props = $props();

  const SHORTCUTS = [
    { key: "1", label: "Overview verdict & telemetry" },
    { key: "2", label: "Deep dive subsystem dossier" },
    { key: "3", label: "Interactive meetup tests" },
    { key: "4", label: "Compare snapshots & verify receipt" },
    { key: "/", label: "Search hardware metrics" },
    { key: "R", label: "Rescan hardware probes" },
    { key: "P", label: "Toggle privacy shield" },
    { key: "T", label: "Switch dark / light theme" },
    { key: "L", label: "Open listing card generator" },
    { key: "S", label: "Toggle UI sounds" },
    { key: "?", label: "Show or hide shortcuts" },
  ];

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div
  class="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-6"
  role="dialog"
  aria-modal="true"
  aria-labelledby="shortcut-sheet-title"
  tabindex="-1"
  onclick={(e) => {
    if (e.target === e.currentTarget) onClose();
  }}
  onkeydown={(e) => {
    if (e.key === "Escape") onClose();
  }}
>
  <div class="popover-surface flex w-full max-w-[520px] flex-col gap-4 rounded-xl p-6">
    <div class="flex items-center justify-between gap-4 border-b border-[var(--border-hairline)] pb-3">
      <div>
        <h2 id="shortcut-sheet-title" class="text-[15px] font-medium text-[var(--text-primary)]">
          Keyboard shortcuts
        </h2>
        <p class="text-[13px] text-[var(--text-muted)]">
          Disabled automatically while capturing keyboard tests
        </p>
      </div>
      <button
        type="button"
        onclick={onClose}
        aria-label="Close shortcuts"
        class="pressable inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border border-[var(--border-hairline)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
      >
        <X size={16} strokeWidth={1.5} />
      </button>
    </div>

    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
      {#each SHORTCUTS as item (item.key)}
        <div
          class="flex items-center justify-between gap-3 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 py-2"
        >
          <span class="text-[13px] text-[var(--text-secondary)]">{item.label}</span>
          <kbd
            class="mono-telemetry inline-flex h-6 min-w-6 shrink-0 items-center justify-center rounded border border-[var(--border-strong)] bg-[var(--bg-surface)] px-2 text-[11px] font-medium text-[var(--text-primary)]"
          >
            {item.key}
          </kbd>
        </div>
      {/each}
    </div>
  </div>
</div>
