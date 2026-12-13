<script lang="ts">
  import { Calculator, ChevronDown, ChevronUp, Copy } from "lucide-svelte";
  import { estimateNegotiation } from "../api";
  import type { NegotiationEstimate, RepairLineItem } from "../types";

  interface Props {
    redact: boolean;
    source: string;
    modelTitle: string;
    onNotify: (msg: string, chime?: boolean) => void;
  }

  let { redact, source, modelTitle, onNotify }: Props = $props();

  const CURRENCIES = [
    { code: "USD", symbol: "$", multiplier: 1 },
    { code: "EUR", symbol: "€", multiplier: 0.92 },
    { code: "GBP", symbol: "£", multiplier: 0.79 },
    { code: "IDR", symbol: "Rp ", multiplier: 16000 },
  ] as const;

  let expanded = $state(false);
  let currency = $state<"USD" | "EUR" | "GBP" | "IDR">("USD");
  let askingInput = $state("");
  let estimate = $state<NegotiationEstimate | null>(null);
  let customItems = $state<RepairLineItem[]>([]);

  const currencyMeta = $derived(
    CURRENCIES.find((c) => c.code === currency) ?? CURRENCIES[0],
  );

  function formatMoney(amount: number): string {
    const rounded = currency === "IDR" ? Math.round(amount / 1000) * 1000 : Math.round(amount);
    return `${currencyMeta.symbol}${rounded.toLocaleString()}`;
  }

  async function refreshEstimate() {
    const asking = Number(askingInput) || 0;
    try {
      const res = await estimateNegotiation(asking, currency, redact);
      estimate = res;
      const mult = currencyMeta.multiplier;
      customItems = res.line_items.map((item) => ({
        ...item,
        estimated_cost:
          currency === "IDR"
            ? Math.round((item.estimated_cost * mult) / 10000) * 10000
            : Math.round(item.estimated_cost * mult),
      }));
    } catch {
      estimate = null;
      customItems = [];
    }
  }

  $effect(() => {
    // Re-evaluate whenever source, redaction, or currency changes
    void source;
    void redact;
    void currency;
    if (expanded) {
      void refreshEstimate();
    }
  });

  const totalDeduction = $derived(
    customItems.filter((i) => i.enabled).reduce((acc, i) => acc + (Number(i.estimated_cost) || 0), 0),
  );

  const askingNum = $derived(Math.max(0, Number(askingInput) || 0));

  const suggestedOffer = $derived.by(() => {
    if (estimate?.walk_away) return null;
    if (askingNum <= 0) return null;
    return Math.max(0, askingNum - totalDeduction);
  });

  function toggleItem(id: string) {
    customItems = customItems.map((item) =>
      item.finding_id === id ? { ...item, enabled: !item.enabled } : item,
    );
  }

  function updateItemCost(id: string, val: string) {
    const n = Math.max(0, Number(val) || 0);
    customItems = customItems.map((item) =>
      item.finding_id === id ? { ...item, estimated_cost: n } : item,
    );
  }

  async function copyBuyerMessage() {
    const enabled = customItems.filter((i) => i.enabled);
    const lines: string[] = [];
    if (estimate?.walk_away) {
      lines.push(
        `Hi — I ran a hardware check on the ${modelTitle} and found a blocking lock or hardware fault (${estimate.walk_away_reason ?? "unfixable issue"}), so I'll have to pass.`,
      );
    } else if (enabled.length === 0) {
      lines.push(
        `Hi — the hardware check on the ${modelTitle} came back clean with no major repair deductions.`,
      );
      if (askingNum > 0) {
        lines.push(`I'm comfortable at ${formatMoney(askingNum)}.`);
      }
    } else {
      lines.push(`Hi — I ran a hardware inspection on the ${modelTitle}. A few items need work:`);
      for (const item of enabled) {
        lines.push(`- ${item.label}: ~${formatMoney(item.estimated_cost)}`);
      }
      if (suggestedOffer !== null) {
        lines.push(
          `Given ${formatMoney(totalDeduction)} in expected repairs against ${formatMoney(askingNum)}, would you take ${formatMoney(suggestedOffer)}?`,
        );
      } else {
        lines.push(`Total estimated repair allowance: ${formatMoney(totalDeduction)}.`);
      }
    }
    await navigator.clipboard?.writeText(lines.join("\n")).catch(() => {});
    onNotify("Copied buyer message", true);
  }
</script>

<section class="surface-lit flex flex-col rounded-xl">
  <button
    type="button"
    onclick={() => {
      expanded = !expanded;
      if (expanded) void refreshEstimate();
    }}
    class="flex w-full cursor-pointer items-center justify-between gap-3 px-6 py-4 text-left hover:bg-[var(--bg-raised)]/40"
  >
    <div class="flex items-center gap-3">
      <Calculator size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
      <div class="flex flex-col">
        <span class="text-[14px] font-medium text-[var(--text-primary)]">
          Negotiation &amp; repair estimator
        </span>
        <span class="text-[12px] text-[var(--text-muted)]">
          Turn findings into an offline counter-offer with editable local repair costs
        </span>
      </div>
    </div>
    {#if expanded}
      <ChevronUp size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
    {:else}
      <ChevronDown size={16} strokeWidth={1.5} class="text-[var(--text-muted)]" />
    {/if}
  </button>

  {#if expanded}
    <div class="flex flex-col gap-5 border-t border-[var(--border-hairline)] px-6 py-5">
      {#if estimate?.walk_away}
        <div
          class="rounded-lg border border-[var(--status-red-border)] bg-[var(--status-red-tint)] px-4 py-3 text-[13px]"
          style="color: var(--status-red);"
        >
          {estimate.walk_away_reason ?? "Do not negotiate — critical ownership lock or unfixable hardware fault."}
        </div>
      {:else}
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <label class="flex flex-col gap-1.5">
            <span class="text-[12px] text-[var(--text-muted)]">Currency</span>
            <select
              bind:value={currency}
              class="h-9 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-[13px] text-[var(--text-primary)] focus:border-[var(--border-strong)] focus:outline-none"
            >
              {#each CURRENCIES as c (c.code)}
                <option value={c.code}>{c.code}</option>
              {/each}
            </select>
          </label>

          <label class="flex flex-col gap-1.5 sm:col-span-2">
            <span class="text-[12px] text-[var(--text-muted)]">Seller asking price ({currency})</span>
            <input
              type="number"
              min="0"
              step={currency === "IDR" ? "50000" : "10"}
              bind:value={askingInput}
              placeholder={currency === "IDR" ? "e.g. 8500000" : "e.g. 550"}
              class="tabular-nums h-9 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3 text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:border-[var(--border-strong)] focus:outline-none"
            />
          </label>
        </div>

        {#if customItems.length === 0}
          <p class="text-[13px] text-[var(--text-secondary)]">
            No repair deductions triggered from active findings. Hardware looks clean at asking price.
          </p>
        {:else}
          <div class="flex flex-col divide-y divide-[var(--border-hairline)] rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)]">
            {#each customItems as item (item.finding_id)}
              <div class="flex items-center justify-between gap-3 px-4 py-2.5">
                <label class="flex cursor-pointer items-center gap-2.5 text-[13px] text-[var(--text-primary)]">
                  <input
                    type="checkbox"
                    checked={item.enabled}
                    onchange={() => toggleItem(item.finding_id)}
                    class="h-3.5 w-3.5 cursor-pointer accent-[var(--text-primary)]"
                  />
                  <span class={item.enabled ? "" : "text-[var(--text-muted)] line-through"}>
                    {item.label}
                  </span>
                </label>

                <div class="flex items-center gap-1.5">
                  <span class="text-[12px] text-[var(--text-muted)]">{currencyMeta.symbol}</span>
                  <input
                    type="number"
                    min="0"
                    value={item.estimated_cost}
                    oninput={(e) => updateItemCost(item.finding_id, e.currentTarget.value)}
                    disabled={!item.enabled}
                    class="tabular-nums h-7 w-24 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2 text-right text-[12px] text-[var(--text-primary)] disabled:opacity-40"
                  />
                </div>
              </div>
            {/each}
          </div>
        {/if}

        <div class="flex flex-wrap items-center justify-between gap-4 border-t border-[var(--border-hairline)] pt-4">
          <div class="flex flex-wrap items-baseline gap-6">
            <div class="flex flex-col">
              <span class="text-[12px] text-[var(--text-muted)]">Repair deductions</span>
              <span class="tabular-nums text-[16px] font-medium text-[var(--text-primary)]">
                {formatMoney(totalDeduction)}
              </span>
            </div>

            {#if suggestedOffer !== null}
              <div class="flex flex-col">
                <span class="text-[12px] text-[var(--text-muted)]">Suggested offer</span>
                <span
                  class="tabular-nums text-[20px] font-medium"
                  style="color: var(--status-green);"
                >
                  {formatMoney(suggestedOffer)}
                </span>
              </div>
            {/if}
          </div>

          <button
            type="button"
            onclick={copyBuyerMessage}
            class="pressable inline-flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] px-3.5 text-[13px] font-medium text-[var(--text-primary)] hover:bg-[var(--bg-raised)]"
          >
            <Copy size={14} strokeWidth={1.5} />
            <span>Copy buyer message</span>
          </button>
        </div>
      {/if}
    </div>
  {/if}
</section>
