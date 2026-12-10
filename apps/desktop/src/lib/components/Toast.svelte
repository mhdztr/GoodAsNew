<script lang="ts">
  interface Props {
    message: string | null;
    nonce: number;
  }

  let { message, nonce }: Props = $props();
</script>

{#if message}
  {#key nonce}
    <div
      role="status"
      aria-live="polite"
      class="popover-surface toast-enter fixed right-6 bottom-6 z-50 flex items-center gap-3 rounded-xl px-4 py-3 text-[13px] font-medium text-[var(--text-primary)]"
    >
      <svg
        width="16"
        height="16"
        viewBox="0 0 16 16"
        fill="none"
        aria-hidden="true"
        class="shrink-0"
      >
        <path
          d="M3.5 8.5L6.5 11.5L12.5 4.5"
          stroke="var(--status-green)"
          stroke-width="1.75"
          stroke-linecap="round"
          stroke-linejoin="round"
          class="check-draw"
        />
      </svg>
      <span>{message}</span>
    </div>
  {/key}
{/if}
