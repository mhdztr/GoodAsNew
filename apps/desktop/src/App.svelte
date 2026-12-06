<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { CheckCircle2, EyeOff, Laptop, ShieldCheck, Wrench } from "lucide-svelte";

  interface AppInfo {
    name: string;
    version: string;
    os_name: string;
    architecture: string;
    privilege_tier: string;
    verdict_zone: "green" | "yellow" | "red";
    verdict_headline: string;
    verdict_summary: string;
  }

  let appInfo = $state<AppInfo | null>(null);
  let loading = $state(false);
  let statusNote = $state("Ready to verify Phase 0 probe bridge");

  async function inspectBaseline() {
    loading = true;
    statusNote = "Reading baseline probe metadata";
    try {
      appInfo = await invoke<AppInfo>("get_app_info");
      statusNote = "Baseline hardware bridge responded offline";
    } catch {
      appInfo = {
        name: "GoodAsNew",
        version: "0.1.0",
        os_name: "browser-preview",
        architecture: "x86_64",
        privilege_tier: "standard",
        verdict_zone: "yellow",
        verdict_headline: "Baseline scan only",
        verdict_summary:
          "Running outside Tauri runtime; launch via `cargo tauri dev` for native OS probes.",
      };
      statusNote = "Browser preview fallback active";
    } finally {
      loading = false;
    }
  }
</script>

<main class="mx-auto flex min-h-screen max-w-[1040px] flex-col gap-6 p-6">
  <header
    class="flex flex-wrap items-center justify-between gap-4 border-b border-[var(--border-hairline)] pb-4"
  >
    <div class="flex items-center gap-3">
      <div
        class="flex h-9 w-9 items-center justify-center rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-surface)]"
      >
        <Laptop size={18} strokeWidth={1.5} class="text-[var(--text-primary)]" />
      </div>
      <div>
        <h1 class="text-base font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
          GoodAsNew
        </h1>
        <p class="text-xs text-[var(--text-secondary)]">
          Portable second-hand laptop inspector
        </p>
      </div>
    </div>

    <div class="flex items-center gap-2">
      <span
        class="mono-telemetry inline-flex items-center gap-2 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-3 py-1.5 text-xs text-[var(--text-secondary)]"
      >
        <EyeOff size={14} strokeWidth={1.5} />
        Privacy Shield on
      </span>
      <button
        type="button"
        onclick={inspectBaseline}
        disabled={loading}
        class="pressable inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg bg-[var(--text-primary)] px-3 text-xs font-medium text-[#111214] hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-60"
      >
        <Wrench size={14} strokeWidth={1.5} />
        {loading ? "Checking" : "Run baseline check"}
      </button>
    </div>
  </header>

  <section
    class="rounded-2xl border p-6"
    style={appInfo?.verdict_zone === "green"
      ? "background: var(--status-green-tint); border-color: var(--status-green-border);"
      : "background: var(--status-yellow-tint); border-color: var(--status-yellow-border);"}
  >
    <div class="flex items-start justify-between gap-4">
      <div class="flex flex-col gap-2">
        <div class="flex items-center gap-2">
          <CheckCircle2
            size={18}
            strokeWidth={1.5}
            style={appInfo?.verdict_zone === "green"
              ? "color: var(--status-green);"
              : "color: var(--status-yellow);"}
          />
          <span class="mono-telemetry text-xs font-medium text-[var(--text-secondary)]">
            Phase 0 · Workspace baseline
          </span>
        </div>
        <h2 class="text-xl font-semibold tracking-[-0.02em] text-[var(--text-primary)]">
          {appInfo ? appInfo.verdict_headline : "Bench ready for Phase 1–10 build"}
        </h2>
        <p class="max-w-2xl text-sm leading-relaxed text-[var(--text-secondary)]">
          {appInfo
            ? appInfo.verdict_summary
            : "No telemetry, no installer, and zero background services. Trigger the baseline check to verify the Rust Tauri v2 command bridge."}
        </p>
      </div>
      {#if appInfo}
        <span
          class="mono-telemetry rounded-md border border-[var(--border-hairline)] bg-[var(--bg-surface)] px-2.5 py-1 text-xs text-[var(--text-primary)]"
        >
          v{appInfo.version}
        </span>
      {/if}
    </div>
  </section>

  <section class="grid grid-cols-1 gap-4 sm:grid-cols-3">
    <article
      class="flex flex-col gap-2 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
    >
      <div class="flex items-center gap-2 text-[var(--text-secondary)]">
        <ShieldCheck size={16} strokeWidth={1.5} />
        <span class="text-xs font-medium">Offline guarantee</span>
      </div>
      <p class="mono-telemetry text-lg font-medium text-[var(--text-primary)]">0 network calls</p>
      <p class="text-xs text-[var(--text-muted)]">Safe to run directly on a seller machine</p>
    </article>

    <article
      class="flex flex-col gap-2 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
    >
      <div class="flex items-center gap-2 text-[var(--text-secondary)]">
        <Laptop size={16} strokeWidth={1.5} />
        <span class="text-xs font-medium">Target platform</span>
      </div>
      <p class="mono-telemetry text-lg font-medium text-[var(--text-primary)]">
        {appInfo ? `${appInfo.os_name} · ${appInfo.architecture}` : "Win / macOS / Linux"}
      </p>
      <p class="text-xs text-[var(--text-muted)]">
        Tier: {appInfo ? appInfo.privilege_tier : "standard (no admin wall)"}
      </p>
    </article>

    <article
      class="flex flex-col gap-2 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
    >
      <div class="flex items-center gap-2 text-[var(--text-secondary)]">
        <Wrench size={16} strokeWidth={1.5} />
        <span class="text-xs font-medium">Bridge status</span>
      </div>
      <p class="text-sm font-medium text-[var(--text-primary)]">{statusNote}</p>
      <p class="text-xs text-[var(--text-muted)]">Active spec: .agents/PHASES.md</p>
    </article>
  </section>
</main>
