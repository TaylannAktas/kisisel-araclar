<script lang="ts">
  import { act } from "./store.svelte";
  import type { AppState } from "./types";

  let { s }: { s: AppState } = $props();

  const total = $derived(s.tasks.length);
  const done = $derived(s.tasks.filter((t) => t.status === "done").length);
  const C = 94.25;
  const offset = $derived((C * (1 - (total ? done / total : 0))).toFixed(2));
</script>

<div class="wrap">
  <button
    type="button"
    class="tab"
    aria-label="Görev panelini aç"
    title="Görev panelini aç"
    onclick={() => act({ type: "setPanelOpen", open: true })}
  >
    <svg width="36" height="36" viewBox="0 0 36 36" aria-hidden="true">
      <circle cx="18" cy="18" r="15" fill="none" stroke="var(--line)" stroke-width="3" />
      <circle
        cx="18"
        cy="18"
        r="15"
        fill="none"
        stroke="var(--accent)"
        stroke-width="3"
        stroke-linecap="round"
        stroke-dasharray={C}
        stroke-dashoffset={offset}
        transform="rotate(-90 18 18)"
      />
    </svg>
    <span class="count tnum">{done}/{total}</span>
    <span class="label">Bugün</span>
  </button>
</div>

<style>
  .wrap {
    height: 100%;
    padding: 16px 0 16px 16px;
  }
  .tab {
    width: 100%;
    height: 100%;
    border: 1px solid var(--border);
    border-right: none;
    border-radius: 14px 0 0 14px;
    background: var(--surface);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 0;
    box-shadow: -4px 0 12px var(--shadow);
  }
  .count {
    font-size: 15px;
    font-weight: 600;
  }
  .label {
    font-size: 12px;
    color: var(--ink2);
  }
</style>
