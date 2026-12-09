<script lang="ts">
  import { AlertTriangle, CheckCircle2, Keyboard, RotateCcw } from "lucide-svelte";

  interface Props {
    status: boolean | null;
    onSetStatus: (val: boolean | null) => void;
  }

  let { status, onSetStatus }: Props = $props();

  interface KeyDef {
    code: string;
    label: string;
    span?: number;
  }

  const ROWS: KeyDef[][] = [
    [
      { code: "Escape", label: "Esc" },
      { code: "F1", label: "F1" },
      { code: "F2", label: "F2" },
      { code: "F3", label: "F3" },
      { code: "F4", label: "F4" },
      { code: "F5", label: "F5" },
      { code: "F6", label: "F6" },
      { code: "F7", label: "F7" },
      { code: "F8", label: "F8" },
      { code: "F9", label: "F9" },
      { code: "F10", label: "F10" },
      { code: "F11", label: "F11" },
      { code: "F12", label: "F12" },
      { code: "Delete", label: "Del" },
    ],
    [
      { code: "Backquote", label: "`" },
      { code: "Digit1", label: "1" },
      { code: "Digit2", label: "2" },
      { code: "Digit3", label: "3" },
      { code: "Digit4", label: "4" },
      { code: "Digit5", label: "5" },
      { code: "Digit6", label: "6" },
      { code: "Digit7", label: "7" },
      { code: "Digit8", label: "8" },
      { code: "Digit9", label: "9" },
      { code: "Digit0", label: "0" },
      { code: "Minus", label: "-" },
      { code: "Equal", label: "=" },
      { code: "Backspace", label: "Bksp", span: 2 },
    ],
    [
      { code: "Tab", label: "Tab", span: 2 },
      { code: "KeyQ", label: "Q" },
      { code: "KeyW", label: "W" },
      { code: "KeyE", label: "E" },
      { code: "KeyR", label: "R" },
      { code: "KeyT", label: "T" },
      { code: "KeyY", label: "Y" },
      { code: "KeyU", label: "U" },
      { code: "KeyI", label: "I" },
      { code: "KeyO", label: "O" },
      { code: "KeyP", label: "P" },
      { code: "BracketLeft", label: "[" },
      { code: "BracketRight", label: "]" },
      { code: "Backslash", label: "\\" },
    ],
    [
      { code: "CapsLock", label: "Caps", span: 2 },
      { code: "KeyA", label: "A" },
      { code: "KeyS", label: "S" },
      { code: "KeyD", label: "D" },
      { code: "KeyF", label: "F" },
      { code: "KeyG", label: "G" },
      { code: "KeyH", label: "H" },
      { code: "KeyJ", label: "J" },
      { code: "KeyK", label: "K" },
      { code: "KeyL", label: "L" },
      { code: "Semicolon", label: ";" },
      { code: "Quote", label: "'" },
      { code: "Enter", label: "Enter", span: 2 },
    ],
    [
      { code: "ShiftLeft", label: "Shift", span: 2 },
      { code: "KeyZ", label: "Z" },
      { code: "KeyX", label: "X" },
      { code: "KeyC", label: "C" },
      { code: "KeyV", label: "V" },
      { code: "KeyB", label: "B" },
      { code: "KeyN", label: "N" },
      { code: "KeyM", label: "M" },
      { code: "Comma", label: "," },
      { code: "Period", label: "." },
      { code: "Slash", label: "/" },
      { code: "ShiftRight", label: "Shift", span: 2 },
      { code: "ArrowUp", label: "Up" },
    ],
    [
      { code: "ControlLeft", label: "Ctrl" },
      { code: "MetaLeft", label: "Win" },
      { code: "AltLeft", label: "Alt" },
      { code: "Space", label: "Space", span: 5 },
      { code: "AltRight", label: "Alt" },
      { code: "ControlRight", label: "Ctrl" },
      { code: "ArrowLeft", label: "Left" },
      { code: "ArrowDown", label: "Down" },
      { code: "ArrowRight", label: "Right" },
    ],
  ];

  const totalKeys = ROWS.reduce((acc, row) => acc + row.length, 0);

  let captureActive = $state(false);
  let activeCodes = $state<string[]>([]);
  let testedCodes = $state<string[]>([]);
  let chatterWarnings = $state<string[]>([]);
  let lastKeyLabel = $state("Click 'Start key capture' then type");
  let lastDownTs: Record<string, number> = {};

  function handleKeyDown(e: KeyboardEvent) {
    if (!captureActive) return;
    e.preventDefault();
    const code = e.code;
    lastKeyLabel = `${code} (${e.key === " " ? "Space" : e.key})`;
    if (!activeCodes.includes(code)) {
      activeCodes = [...activeCodes, code];
    }
    if (!testedCodes.includes(code)) {
      testedCodes = [...testedCodes, code];
    }

    if (!e.repeat) {
      const now = performance.now();
      const prev = lastDownTs[code];
      if (prev !== undefined && now - prev < 35 && !chatterWarnings.includes(code)) {
        chatterWarnings = [...chatterWarnings, code];
      }
      lastDownTs[code] = now;
    }
  }

  function handleKeyUp(e: KeyboardEvent) {
    if (!captureActive) return;
    e.preventDefault();
    activeCodes = activeCodes.filter((c) => c !== e.code);
  }

  function resetKeys() {
    activeCodes = [];
    testedCodes = [];
    chatterWarnings = [];
    lastDownTs = {};
    lastKeyLabel = "Reset — press keys to test";
  }
</script>

<svelte:window onkeydown={handleKeyDown} onkeyup={handleKeyUp} />

<section
  class="flex flex-col gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5"
>
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div class="flex items-center gap-2">
      <Keyboard size={16} strokeWidth={1.5} class="text-[var(--text-secondary)]" />
      <h3 class="text-sm font-semibold text-[var(--text-primary)]">Keyboard &amp; chatter test</h3>
      <span class="mono-telemetry text-xs text-[var(--text-muted)]">
        {testedCodes.length} / {totalKeys} keys verified
      </span>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <span class="mono-telemetry text-xs text-[var(--text-secondary)]">{lastKeyLabel}</span>

      <button
        type="button"
        onclick={() => (captureActive = !captureActive)}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2.5 text-xs font-medium {captureActive
          ? 'bg-[var(--accent-btn-bg)] text-[var(--accent-btn-fg)]'
          : 'border border-[var(--border-strong)] bg-[var(--bg-canvas)] text-[var(--text-primary)]'}"
      >
        {captureActive ? "Capturing keys (click to stop)" : "Start key capture"}
      </button>

      <button
        type="button"
        onclick={resetKeys}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-2 text-xs text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
      >
        <RotateCcw size={12} strokeWidth={1.5} />
        <span>Reset</span>
      </button>

      <button
        type="button"
        onclick={() => onSetStatus(status === true ? null : true)}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2 text-xs font-medium {status ===
        true
          ? 'border-[var(--status-green-border)] bg-[var(--status-green-tint)] text-[var(--status-green)]'
          : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
      >
        <CheckCircle2 size={13} strokeWidth={1.5} />
        <span>Pass</span>
      </button>

      <button
        type="button"
        onclick={() => onSetStatus(status === false ? null : false)}
        class="pressable inline-flex h-7 cursor-pointer items-center gap-1 rounded-md border px-2 text-xs font-medium {status ===
        false
          ? 'border-[var(--status-red-border)] bg-[var(--status-red-tint)] text-[var(--status-red)]'
          : 'border-[var(--border-hairline)] bg-[var(--bg-canvas)] text-[var(--text-secondary)]'}"
      >
        <AlertTriangle size={13} strokeWidth={1.5} />
        <span>Issue</span>
      </button>
    </div>
  </div>

  {#if chatterWarnings.length > 0}
    <p
      class="mono-telemetry rounded-lg border border-[var(--status-yellow-border)] bg-[var(--status-yellow-tint)] px-3 py-2 text-xs"
      style="color: var(--status-yellow);"
    >
      Possible key chatter (&lt;35 ms double trigger) detected on: {chatterWarnings.join(", ")}
    </p>
  {/if}

  <div class="overflow-x-auto pb-1">
    <div class="flex min-w-[680px] flex-col gap-1.5">
      {#each ROWS as row, rIdx (rIdx)}
        <div class="flex gap-1.5">
          {#each row as key (key.code)}
            {@const isPressed = activeCodes.includes(key.code)}
            {@const isTested = testedCodes.includes(key.code)}
            <div
              class="mono-telemetry flex h-8 items-center justify-center rounded border px-1.5 text-[11px] font-medium select-none"
              style="flex: {key.span ?? 1} 1 0%; {isPressed
                ? 'background: var(--accent-btn-bg); color: var(--accent-btn-fg); border-color: var(--accent-btn-bg);'
                : isTested
                  ? 'background: var(--status-green-tint); color: var(--status-green); border-color: var(--status-green-border);'
                  : 'background: var(--bg-canvas); color: var(--text-secondary); border-color: var(--border-hairline);'}"
            >
              {key.label}
            </div>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</section>
