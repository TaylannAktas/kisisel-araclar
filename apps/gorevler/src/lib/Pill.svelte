<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { clock, urgencyColor } from "./format";
  import { act, currentTask, isDark, progress, remainingMs, store } from "./store.svelte";
  import type { AppState } from "./types";

  let { s }: { s: AppState } = $props();

  const C = 97.39;
  const cur = $derived(currentTask(s));
  const expired = $derived(cur?.status === "expired");
  const running = $derived(cur?.status === "running");
  const offset = $derived(cur ? (C * (1 - progress(cur, store.now))).toFixed(2) : C);
  // Süre azaldıkça sarıdan kırmızıya dönen renk; yarıdan önce null.
  const urgent = $derived(cur && !expired ? urgencyColor(1 - progress(cur, store.now), isDark(s)) : null);
  const toggleLabel = $derived(expired ? "5 dakika ekle ve devam et" : running ? "Durdur" : "Devam et");

  function toggle() {
    if (!cur) return;
    if (expired) act({ type: "extend", id: cur.id, minutes: 5 });
    else act({ type: "toggle", id: cur.id });
  }

  // Sürükleme: kartın herhangi bir yerinden basılı tutup 4 pikselden fazla
  // oynatınca başlar. Kısa tıklar butonlara eskisi gibi gider; imleç ancak
  // sürükleme başlayınca yakalanır, yoksa tık butona ulaşmazdı. Kartın yerini
  // Rust tarafı imlece göre hesaplar ve bırakınca kaydeder.
  type Drag = { x: number; y: number; gx: number; gy: number; id: number; el: HTMLElement; moved: boolean };
  let drag: Drag | null = null;
  let busy = false;
  let dragging = $state(false);
  let swallowClick = false;

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    const el = e.currentTarget as HTMLElement;
    const r = el.getBoundingClientRect();
    drag = {
      x: e.screenX,
      y: e.screenY,
      // Tutulan noktanın kartın ortasına uzaklığı.
      gx: e.clientX - (r.left + r.width / 2),
      gy: e.clientY - (r.top + r.height / 2),
      id: e.pointerId,
      el,
      moved: false,
    };
  }

  function move(e: PointerEvent) {
    if (!drag) return;
    if (!drag.moved) {
      if (Math.hypot(e.screenX - drag.x, e.screenY - drag.y) < 4) return;
      drag.moved = true;
      dragging = true;
      drag.el.setPointerCapture(drag.id);
    }
    if (busy) return; // bir önceki taşıma bitmeden yenisini yollama
    busy = true;
    invoke("pill_drag", { grabX: drag.gx, grabY: drag.gy, drop: false }).finally(() => (busy = false));
  }

  async function up() {
    const d = drag;
    drag = null;
    if (!d?.moved) return;
    // Bırakınca gelen tık bir butona düşüp görevi durdurmasın.
    swallowClick = true;
    setTimeout(() => (swallowClick = false));
    await invoke("pill_drag", { grabX: d.gx, grabY: d.gy, drop: true });
    dragging = false;
  }

  function clickCapture(e: MouseEvent) {
    if (!swallowClick) return;
    swallowClick = false;
    e.stopPropagation();
    e.preventDefault();
  }
</script>

{#if cur}
  <div class="wrap">
    <!-- Sürükleme yalnızca fareyle; klavyeyle kullanım butonlardan. -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <aside
      class="pill"
      class:dragging
      aria-label="Şu anki görev"
      title="Sürükleyerek taşıyabilirsin"
      onpointerdown={down}
      onpointermove={move}
      onpointerup={up}
      onpointercancel={up}
      onclickcapture={clickCapture}
    >
      <button
        type="button"
        class="ring"
        class:warn={expired}
        style:color={urgent}
        aria-label={toggleLabel}
        title={toggleLabel}
        onclick={toggle}
      >
        <svg width="36" height="36" viewBox="0 0 36 36" aria-hidden="true">
          <circle
            cx="18"
            cy="18"
            r="15.5"
            fill={expired ? "var(--warn-soft)" : "var(--soft)"}
            stroke="var(--soft2)"
            stroke-width="2.5"
          />
          <circle
            cx="18"
            cy="18"
            r="15.5"
            fill="none"
            stroke={expired ? "var(--warn)" : (urgent ?? "var(--accent)")}
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-dasharray={C}
            stroke-dashoffset={offset}
            transform="rotate(-90 18 18)"
          />
        </svg>
        {#if expired}
          <span class="plus">+5</span>
        {:else if running}
          <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <rect x="5" y="4" width="5" height="16" rx="1.2" /><rect x="14" y="4" width="5" height="16" rx="1.2" />
          </svg>
        {:else}
          <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" style="margin-left: 2px">
            <path d="M7 4.8v14.4a1 1 0 0 0 1.52.85l11.5-7.2a1 1 0 0 0 0-1.7L8.52 3.95A1 1 0 0 0 7 4.8z" />
          </svg>
        {/if}
      </button>
      <button
        type="button"
        class="body"
        aria-label="{cur.title}, görev panelini aç"
        onclick={() => act({ type: "setPanelOpen", open: true })}
      >
        <span class="title">{cur.title}</span>
        {#if expired}
          <span class="time warn">Süre doldu</span>
        {:else}
          <span class="time tnum" class:muted={!running && !urgent} style:color={urgent}>{clock(remainingMs(cur, store.now))}</span>
        {/if}
      </button>
      <button
        type="button"
        class="icon-btn round"
        aria-label="Tamamlandı olarak işaretle"
        title="Bitir"
        onclick={() => act({ type: "complete", id: cur.id })}
      >
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M5 12.5l4.5 4.5L19 7.5" />
        </svg>
      </button>
    </aside>
  </div>
{/if}

<style>
  /* Pencere boyutu yerleşime göre değişiyor (ekran köşesinde gölge payıyla,
     görev çubuğunda çubuk yüksekliğinde); kart her durumda ortada kalır. */
  .wrap {
    height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .pill {
    width: 272px;
    height: 44px;
    border-radius: 22px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--ring), 0 4px 12px var(--shadow);
    padding: 0 4px;
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: grab;
    touch-action: none;
  }
  .pill.dragging,
  .pill.dragging * {
    cursor: grabbing;
  }
  .ring {
    position: relative;
    width: 36px;
    height: 36px;
    flex: none;
    border: none;
    border-radius: 18px;
    background: transparent;
    padding: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--accent);
  }
  .ring.warn {
    color: var(--warn);
  }
  .ring > svg:first-child {
    position: absolute;
    inset: 0;
  }
  .ring > :not(:first-child) {
    position: relative;
  }
  .plus {
    font-size: 11px;
    font-weight: 600;
  }
  .body {
    flex: 1;
    min-width: 0;
    height: 36px;
    border: none;
    background: transparent;
    padding: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
  }
  .title {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .time {
    font-size: 14px;
    font-weight: 600;
    white-space: nowrap;
  }
  .time.muted {
    color: var(--ink3);
  }
  .time.warn {
    color: var(--warn);
    font-size: 13px;
  }
  .round {
    width: 36px;
    height: 36px;
    border-radius: 18px;
  }
</style>
