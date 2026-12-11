<script lang="ts">
  import { tick } from "svelte";
  import { clock, dayLabel, duration } from "./format";
  import { act, isDark, remainingMs, store } from "./store.svelte";
  import { hoverSound, sound, toggleSound } from "./sound.svelte";
  import type { AppState, Task } from "./types";

  let { s }: { s: AppState } = $props();

  const active = $derived(s.tasks.filter((t) => t.status !== "done"));
  const done = $derived(s.tasks.filter((t) => t.status === "done"));
  const total = $derived(s.tasks.length);
  const remaining = $derived(active.reduce((a, t) => a + remainingMs(t, store.now), 0));
  const carried = $derived(active.filter((t) => t.carried).length);
  const dark = $derived(isDark(s));

  // Liste / düzenleme görünümü
  let view = $state<"list" | "edit">("list");
  let editingId = $state<string | null>(null);
  let draftTitle = $state("");
  let draftDesc = $state("");
  let draftDur = $state(60);
  let titleInput = $state<HTMLInputElement>();
  let showDone = $state(false);

  // Sürükle-bırak
  let dragIdx = $state<number | null>(null);
  let overIdx = $state<number | null>(null);

  // Silmeyi geri al
  let undo = $state<{ task: Task; index: number } | null>(null);
  let undoTimer: ReturnType<typeof setTimeout> | undefined;

  const editIdx = $derived(active.findIndex((t) => t.id === editingId));
  const cantSave = $derived(!draftTitle.trim());
  const chips: [number, string][] = [
    [15, "15 dk"],
    [30, "30 dk"],
    [45, "45 dk"],
    [60, "1 sa"],
    [90, "1,5 sa"],
    [120, "2 sa"],
  ];

  async function openEdit(t: Task | null) {
    editingId = t?.id ?? null;
    draftTitle = t?.title ?? "";
    draftDesc = t?.desc ?? "";
    draftDur = t?.durationMin ?? 60;
    view = "edit";
    await tick();
    titleInput?.focus();
  }

  function closeEdit() {
    view = "list";
  }

  async function save() {
    if (cantSave) return;
    const durationMin = Math.max(1, Math.min(600, Math.round(draftDur) || 1));
    if (editingId) {
      await act({ type: "update", id: editingId, title: draftTitle, desc: draftDesc, durationMin });
    } else {
      await act({ type: "add", title: draftTitle, desc: draftDesc, durationMin });
    }
    view = "list";
  }

  async function remove() {
    const index = s.tasks.findIndex((t) => t.id === editingId);
    if (index < 0) return;
    const task = $state.snapshot(s.tasks[index]) as Task;
    await act({ type: "delete", id: task.id });
    view = "list";
    undo = { task, index };
    clearTimeout(undoTimer);
    undoTimer = setTimeout(() => (undo = null), 6000);
  }

  function restore() {
    if (!undo) return;
    clearTimeout(undoTimer);
    act({ type: "restore", task: undo.task, index: undo.index });
    undo = null;
  }

  function move(from: number, to: number) {
    if (to < 0 || to >= active.length || from === to) return;
    act({ type: "move", from, to });
  }

  function keyMove(e: KeyboardEvent, i: number) {
    if (!e.altKey) return;
    if (e.key === "ArrowUp") {
      e.preventDefault();
      move(i, i - 1);
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      move(i, i + 1);
    }
  }

  function onDrop(e: DragEvent, i: number) {
    e.preventDefault();
    const from = dragIdx;
    dragIdx = overIdx = null;
    if (from != null) move(from, i);
  }

  function editKey(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      closeEdit();
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      save();
    }
  }

  function timeLabel(t: Task): string {
    if (t.status === "expired") return "Süre doldu";
    if (t.status === "idle") return "Başlamadı";
    return clock(remainingMs(t, store.now));
  }
</script>

<div class="wrap">
  <section class="panel" aria-label="Bugünkü görevler" {@attach hoverSound}>
    {#if view === "list"}
      <header class="head">
        <div class="titles">
          <h1>Bugün</h1>
          <div class="date">{dayLabel(s.day)}</div>
        </div>
        <div class="actions">
          <button
            type="button"
            class="icon-btn"
            aria-label={sound.on ? "Sesi kapat" : "Sesi aç"}
            aria-pressed={sound.on}
            title={sound.on ? "Sesi kapat" : "Sesi aç"}
            onclick={toggleSound}
          >
            {#if sound.on}
              <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" /><path d="M15.5 9a4 4 0 0 1 0 6" /><path d="M18.5 6.5a7.5 7.5 0 0 1 0 11" /></svg>
            {:else}
              <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z" /><path d="M16 9.5l5 5M21 9.5l-5 5" /></svg>
            {/if}
          </button>
          <button
            type="button"
            class="icon-btn"
            aria-label={dark ? "Açık temaya geç" : "Koyu temaya geç"}
            title={dark ? "Açık temaya geç" : "Koyu temaya geç"}
            onclick={() => act({ type: "setTheme", theme: dark ? "light" : "dark" })}
          >
            {#if dark}
              <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="4" /><path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4L6 18M18 6l1.4-1.4" /></svg>
            {:else}
              <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z" /></svg>
            {/if}
          </button>
          <button
            type="button"
            class="icon-btn"
            aria-label="Paneli gizle"
            title="Paneli gizle"
            onclick={() => act({ type: "setPanelOpen", open: false })}
          >
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style:transform={s.tab?.side === "left" ? "scaleX(-1)" : null}><path d="M10 7l5 5-5 5" /><path d="M19 5v14" /></svg>
          </button>
        </div>
      </header>

      <div class="summary">
        <div class="summary-row">
          <span>{total} görevden {done.length} tanesi bitti</span>
          <span class="muted">Kalan {duration(Math.ceil(remaining / 60_000))}</span>
        </div>
        <div class="bar"><div style="width: {total ? (done.length / total) * 100 : 0}%"></div></div>
        {#if carried > 0}
          <div class="carried-note">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 12h13" /><path d="M13 7l5 5-5 5" /><path d="M20 5v14" /></svg>
            Dün bitmeyen {carried} görev bugüne aktarıldı
          </div>
        {/if}
      </div>

      <div class="list">
        {#if total === 0}
          <p class="empty">Bugün için görev yok. Aşağıdan ilk görevini ekle.</p>
        {:else if active.length === 0}
          <p class="empty">Bugünkü görevlerin hepsi bitti.</p>
        {/if}

        <ul>
          {#each active as t, i (t.id)}
            <li
              class="row"
              class:running={t.status === "running"}
              class:expired={t.status === "expired"}
              class:dragging={dragIdx === i}
              class:drop-target={dragIdx != null && overIdx === i && dragIdx !== i}
              draggable="true"
              ondragstart={(e) => {
                e.dataTransfer?.setData("text/plain", t.id);
                if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
                dragIdx = i;
              }}
              ondragover={(e) => {
                e.preventDefault();
                overIdx = i;
              }}
              ondrop={(e) => onDrop(e, i)}
              ondragend={() => (dragIdx = overIdx = null)}
            >
              <span class="grip" title="Sürükle ya da Alt+↑/↓ ile taşı" aria-hidden="true">
                <svg width="10" height="16" viewBox="0 0 10 16" fill="currentColor"><circle cx="2.5" cy="3" r="1.3" /><circle cx="7.5" cy="3" r="1.3" /><circle cx="2.5" cy="8" r="1.3" /><circle cx="7.5" cy="8" r="1.3" /><circle cx="2.5" cy="13" r="1.3" /><circle cx="7.5" cy="13" r="1.3" /></svg>
              </span>
              <button
                type="button"
                class="check"
                aria-label="Tamamlandı olarak işaretle"
                aria-pressed="false"
                onclick={() => act({ type: "complete", id: t.id })}
              >
                <span class="box"></span>
              </button>
              <button
                type="button"
                class="main"
                aria-label="{t.title}, düzenle. Alt ve ok tuşlarıyla taşı."
                onclick={() => openEdit(t)}
                onkeydown={(e) => keyMove(e, i)}
              >
                <span class="title-line">
                  <span class="title">{t.title}</span>
                  {#if t.carried}
                    <span class="tag" title="Dün bitmediği için bugüne aktarıldı">Dünden</span>
                  {/if}
                </span>
                {#if t.desc}
                  <span class="desc">{t.desc}</span>
                {/if}
              </button>
              <span class="meta tnum">
                <span class="time">{timeLabel(t)}</span>
                <span class="dur">{duration(t.durationMin)}</span>
              </span>
              {#if t.status === "expired"}
                <button
                  type="button"
                  class="extend"
                  aria-label="{t.title} görevine 5 dakika ekle ve devam et"
                  onclick={() => act({ type: "extend", id: t.id, minutes: 5 })}
                >+5 dk</button>
              {:else}
                <button
                  type="button"
                  class="play"
                  class:on={t.status === "running"}
                  aria-label={t.status === "running" ? `${t.title} görevini durdur` : `${t.title} görevini başlat`}
                  onclick={() => act({ type: "toggle", id: t.id })}
                >
                  {#if t.status === "running"}
                    <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><rect x="5" y="4" width="5" height="16" rx="1.2" /><rect x="14" y="4" width="5" height="16" rx="1.2" /></svg>
                  {:else}
                    <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M7 4.8v14.4a1 1 0 0 0 1.52.85l11.5-7.2a1 1 0 0 0 0-1.7L8.52 3.95A1 1 0 0 0 7 4.8z" /></svg>
                  {/if}
                </button>
              {/if}
            </li>
          {/each}
        </ul>

        {#if done.length > 0}
          <div class="done-section">
            <button type="button" class="done-toggle" aria-expanded={showDone} onclick={() => (showDone = !showDone)}>
              <svg class:open={showDone} width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>
              Tamamlananlar
              <span class="muted3 tnum">{done.length}</span>
            </button>
            {#if showDone}
              <ul>
                {#each done as t (t.id)}
                  <li class="row done-row">
                    <button
                      type="button"
                      class="check"
                      aria-label="Bitmedi olarak işaretle"
                      aria-pressed="true"
                      onclick={() => act({ type: "complete", id: t.id })}
                    >
                      <span class="box on">
                        <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="var(--on-accent)" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
                      </span>
                    </button>
                    <button type="button" class="main done-title" aria-label="{t.title}, tamamlandı. Düzenle." onclick={() => openEdit(t)}>
                      <span class="title">{t.title}</span>
                    </button>
                    <span class="dur muted3">{duration(t.durationMin)}</span>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      </div>

      <footer class="foot">
        <button type="button" class="add" onclick={() => openEdit(null)}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
          Görev ekle
        </button>
      </footer>

      {#if undo}
        <div class="toast" role="status">
          <span class="toast-text">“{undo.task.title}” silindi</span>
          <button type="button" onclick={restore}>Geri al</button>
        </div>
      {/if}
    {:else}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="editor" onkeydown={editKey}>
        <header class="edit-head">
          <button type="button" class="icon-btn" aria-label="Listeye dön" title="Listeye dön (Esc)" onclick={closeEdit}>
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
          </button>
          <h2>{editingId ? "Görevi düzenle" : "Yeni görev"}</h2>
        </header>

        <div class="fields">
          <div class="field">
            <label for="task-title">Görev adı</label>
            <input
              id="task-title"
              type="text"
              bind:this={titleInput}
              bind:value={draftTitle}
              placeholder="Örn. Rapor yazma"
              maxlength="200"
              onkeydown={(e) => {
                if (e.key === "Enter" && !e.ctrlKey && !e.metaKey) {
                  e.preventDefault();
                  save();
                }
              }}
            />
          </div>
          <div class="field">
            <label for="task-desc">Açıklama</label>
            <textarea id="task-desc" rows="4" bind:value={draftDesc} placeholder="Notlar, alt adımlar, bağlantılar"></textarea>
          </div>
          <div class="field">
            <div id="dur-label" class="label">Süre</div>
            <div class="chips" role="group" aria-labelledby="dur-label">
              {#each chips as [min, label] (min)}
                <button type="button" class="chip" class:on={draftDur === min} aria-pressed={draftDur === min} onclick={() => (draftDur = min)}>{label}</button>
              {/each}
            </div>
            <div class="custom">
              <label for="task-min">Özel süre</label>
              <input id="task-min" type="number" min="1" max="600" bind:value={draftDur} class="tnum" />
              <span>dakika</span>
            </div>
          </div>
          {#if editIdx >= 0 && active.length > 1}
            <div class="order">
              <span>Sıra: {editIdx + 1} / {active.length}</span>
              <button type="button" class="ghost" disabled={editIdx <= 0} onclick={() => move(editIdx, editIdx - 1)}>Yukarı taşı</button>
              <button type="button" class="ghost" disabled={editIdx === active.length - 1} onclick={() => move(editIdx, editIdx + 1)}>Aşağı taşı</button>
            </div>
          {/if}
          {#if editingId}
            <button type="button" class="delete" onclick={remove}>Görevi sil</button>
          {/if}
        </div>

        <footer class="edit-foot">
          <button type="button" class="ghost lg" onclick={closeEdit}>Vazgeç</button>
          <button type="button" class="primary" disabled={cantSave} onclick={save}>{editingId ? "Kaydet" : "Görevi ekle"}</button>
        </footer>
      </div>
    {/if}
  </section>
</div>

<style>
  .wrap {
    height: 100%;
    padding: 16px;
  }
  .panel {
    position: relative;
    height: 100%;
    border-radius: 12px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--ring), 0 6px 14px var(--shadow);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  /* Başlık */
  .head {
    padding: 18px 12px 14px 20px;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
  }
  h1 {
    margin: 0;
    font-size: 20px;
    line-height: 26px;
    font-weight: 600;
  }
  .date {
    font-size: 13px;
    line-height: 18px;
    color: var(--ink2);
  }
  .actions {
    display: flex;
    gap: 2px;
  }

  /* Özet */
  .summary {
    padding: 0 20px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    border-bottom: 1px solid var(--line);
  }
  .summary-row {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    line-height: 18px;
  }
  .muted {
    color: var(--ink2);
  }
  .muted3 {
    color: var(--ink3);
  }
  .bar {
    height: 4px;
    border-radius: 2px;
    background: var(--line);
    overflow: hidden;
  }
  .bar > div {
    height: 4px;
    background: var(--accent);
    transition: width 300ms ease;
  }
  .carried-note {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    line-height: 16px;
    color: var(--ink2);
  }

  /* Liste */
  .list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 0 8px;
  }
  .list::-webkit-scrollbar {
    width: 8px;
  }
  .list::-webkit-scrollbar-thumb {
    background: var(--border);
    border-radius: 4px;
    border: 2px solid var(--surface);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .empty {
    margin: 0;
    padding: 40px 32px 24px;
    text-align: center;
    color: var(--ink2);
    line-height: 20px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 10px 12px 10px 4px;
    transition: background 120ms ease;
  }
  .row:hover {
    background: var(--hover);
  }
  .row.running {
    background: var(--soft);
  }
  .row.expired {
    background: var(--warn-soft);
  }
  .row.dragging {
    opacity: 0.4;
  }
  .row.drop-target {
    box-shadow: inset 0 2px 0 var(--accent);
  }
  .grip {
    width: 16px;
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--ink3);
    opacity: 0.45;
    cursor: grab;
    flex: none;
  }
  .row:hover .grip {
    opacity: 1;
  }
  .check {
    width: 32px;
    height: 32px;
    flex: none;
    border: none;
    background: transparent;
    padding: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .box {
    width: 18px;
    height: 18px;
    border-radius: 9px;
    border: 1.5px solid var(--checkb);
    background: var(--surface);
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .box.on {
    border: none;
    background: var(--accent);
  }
  .main {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    padding: 2px 4px;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .title-line {
    min-width: 0;
    line-height: 20px;
  }
  .title {
    font-size: 14px;
    line-height: 20px;
    font-weight: 500;
    overflow-wrap: anywhere;
  }
  .tag {
    display: inline-block;
    margin-left: 2px;
    vertical-align: 1px;
    white-space: nowrap;
    font-size: 11px;
    line-height: 16px;
    font-weight: 500;
    color: var(--ink2);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 0 5px;
  }
  .desc {
    font-size: 12px;
    line-height: 17px;
    color: var(--ink2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .meta {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 1px;
    padding: 0 6px;
    white-space: nowrap;
  }
  .time {
    font-size: 13px;
    line-height: 18px;
    color: var(--ink3);
  }
  .row.running .time {
    color: var(--accent);
    font-weight: 600;
  }
  .row.expired .time {
    color: var(--warn);
    font-weight: 600;
  }
  .dur {
    font-size: 12px;
    line-height: 16px;
    color: var(--ink3);
  }
  .play {
    width: 32px;
    height: 32px;
    flex: none;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--ink);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
  }
  .play.on {
    border: none;
    background: var(--accent);
    color: var(--on-accent);
  }
  .extend {
    height: 32px;
    flex: none;
    border-radius: 16px;
    border: none;
    background: var(--warn);
    color: var(--surface);
    font-size: 12px;
    font-weight: 600;
    padding: 0 10px;
    white-space: nowrap;
  }

  /* Tamamlananlar */
  .done-section {
    margin-top: 6px;
    border-top: 1px solid var(--line);
  }
  .done-toggle {
    width: 100%;
    height: 40px;
    border: none;
    background: transparent;
    color: var(--ink2);
    font-size: 13px;
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 20px;
  }
  .done-toggle svg {
    transition: transform 160ms ease;
  }
  .done-toggle svg.open {
    transform: rotate(90deg);
  }
  .done-row {
    padding: 8px 12px 8px 20px;
  }
  .done-title .title {
    color: var(--ink3);
    font-weight: 400;
    text-decoration: line-through;
  }

  /* Alt kısım */
  .foot {
    padding: 10px 12px 12px;
    border-top: 1px solid var(--line);
  }
  .add {
    width: 100%;
    height: 40px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--accent);
    font-size: 14px;
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
  }
  .add:hover {
    background: var(--hover);
  }
  .toast {
    position: absolute;
    left: 12px;
    right: 12px;
    bottom: 68px;
    min-height: 44px;
    border-radius: 10px;
    background: var(--ink);
    color: var(--surface);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 6px 6px 14px;
    box-shadow: 0 8px 24px var(--shadow);
  }
  .toast-text {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .toast button {
    height: 32px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--toast-accent);
    font-size: 13px;
    font-weight: 600;
    padding: 0 10px;
  }

  /* Düzenleme */
  .editor {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  .edit-head {
    padding: 14px 16px 12px 8px;
    display: flex;
    align-items: center;
    gap: 4px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    margin: 0;
    font-size: 16px;
    line-height: 22px;
    font-weight: 600;
  }
  .fields {
    flex: 1;
    overflow-y: auto;
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .field > label,
  .label {
    font-size: 13px;
    font-weight: 500;
  }
  input[type="text"],
  textarea,
  input[type="number"] {
    border-radius: 8px;
    border: 1px solid var(--fieldb);
    background: var(--surface);
    color: var(--ink);
    font-size: 14px;
  }
  input[type="text"] {
    height: 40px;
    padding: 0 12px;
  }
  textarea {
    line-height: 20px;
    padding: 10px 12px;
    resize: vertical;
    min-height: 64px;
  }
  .chips {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
  }
  .chip {
    height: 34px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    font-size: 13px;
    font-weight: 500;
    padding: 0;
  }
  .chip.on {
    border-color: var(--accent);
    background: var(--soft);
    color: var(--strong);
  }
  .custom {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 2px;
    font-size: 13px;
    color: var(--ink2);
  }
  .custom input {
    width: 72px;
    height: 34px;
    padding: 0 10px;
  }
  .order {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 500;
  }
  .order span {
    flex: 1;
  }
  .ghost {
    height: 32px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    font-size: 13px;
    font-weight: 500;
    padding: 0 10px;
  }
  .ghost:disabled {
    opacity: 0.45;
  }
  .ghost.lg {
    height: 36px;
    font-size: 14px;
    padding: 0 16px;
  }
  .delete {
    align-self: flex-start;
    height: 32px;
    border: none;
    background: transparent;
    color: var(--danger);
    font-size: 13px;
    font-weight: 500;
    padding: 0;
  }
  .edit-foot {
    padding: 12px 20px 16px;
    border-top: 1px solid var(--line);
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .primary {
    height: 36px;
    border-radius: 8px;
    border: none;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 14px;
    font-weight: 500;
    padding: 0 18px;
  }
  .primary:disabled {
    background: var(--offbg);
    color: var(--ph);
  }
</style>
