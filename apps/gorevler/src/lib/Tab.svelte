<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { act } from "./store.svelte";
  import type { AppState, Side } from "./types";

  let { s }: { s: AppState } = $props();

  const total = $derived(s.tasks.length);
  const done = $derived(s.tasks.filter((t) => t.status === "done").length);
  const C = 78.54; // 2πr, r = 12.5
  const offset = $derived((C * (1 - (total ? done / total : 0))).toFixed(2));

  // Sürükleme: basılı tutup 4 pikselden fazla oynatınca başlar, kısa bir
  // tık eskisi gibi paneli açar. Kartın yerini Rust tarafı imlece göre
  // hesaplar; burada yalnızca sürükleme sürerken hangi kenarda olduğu tutulur.
  let drag: { x: number; y: number; grabY: number; moved: boolean } | null = null;
  let busy = false;
  let dragSide = $state<Side | null>(null);
  const side = $derived(dragSide ?? s.tab?.side ?? "right");

  function open() {
    act({ type: "setPanelOpen", open: true });
  }

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag = { x: e.screenX, y: e.screenY, grabY: e.clientY, moved: false };
  }

  function move(e: PointerEvent) {
    if (!drag) return;
    if (!drag.moved && Math.hypot(e.screenX - drag.x, e.screenY - drag.y) < 4) return;
    drag.moved = true;
    if (busy) return; // bir önceki taşıma bitmeden yenisini yollama
    busy = true;
    invoke<Side>("tab_drag", { grabY: drag.grabY, drop: false })
      .then((sd) => {
        if (drag) dragSide = sd;
      })
      .finally(() => (busy = false));
  }

  async function up() {
    const d = drag;
    drag = null;
    if (!d) return;
    if (!d.moved) return open();
    await invoke("tab_drag", { grabY: d.grabY, drop: true });
    dragSide = null;
  }
</script>

<div class="wrap {side}">
  <button
    type="button"
    class="tab {side}"
    aria-label="Görev panelini aç. Sürükleyerek ekranın sağ ya da sol kenarına taşıyabilirsin."
    title="Görev panelini aç (sürükleyerek taşınır)"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onclick={(e) => {
      if (e.detail === 0) open(); // klavyeyle (Enter / Boşluk)
    }}
  >
    <svg width="30" height="30" viewBox="0 0 30 30" aria-hidden="true">
      <circle cx="15" cy="15" r="12.5" fill="none" stroke="var(--line)" stroke-width="3" />
      <circle
        cx="15"
        cy="15"
        r="12.5"
        fill="none"
        stroke="var(--accent)"
        stroke-width="3"
        stroke-linecap="round"
        stroke-dasharray={C}
        stroke-dashoffset={offset}
        transform="rotate(-90 15 15)"
      />
    </svg>
    <span class="count tnum">{done}/{total}</span>
    <span class="label">Bugün</span>
  </button>
</div>

<style>
  .wrap {
    height: 100%;
  }
  .wrap.right {
    padding: 16px 0 16px 16px;
  }
  .wrap.left {
    padding: 16px 16px 16px 0;
  }
  .tab {
    width: 100%;
    height: 100%;
    border: 1px solid var(--border);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 0;
    cursor: grab;
    touch-action: none;
  }
  .tab:active {
    cursor: grabbing;
  }
  .tab.right {
    border-right: none;
    border-radius: 12px 0 0 12px;
    box-shadow: -4px 0 12px var(--shadow);
  }
  .tab.left {
    border-left: none;
    border-radius: 0 12px 12px 0;
    box-shadow: 4px 0 12px var(--shadow);
  }
  .count {
    font-size: 13px;
    font-weight: 600;
  }
  .label {
    font-size: 11px;
    color: var(--ink2);
  }
</style>
