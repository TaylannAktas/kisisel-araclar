<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import Panel from "./lib/Panel.svelte";
  import Pill from "./lib/Pill.svelte";
  import Tab from "./lib/Tab.svelte";
  import { init, isDark, store } from "./lib/store.svelte";

  const view = getCurrentWindow().label;

  onMount(() => {
    init();
  });

  $effect(() => {
    const dark = isDark(store.s);
    document.documentElement.classList.toggle("t-dark", dark);
    document.documentElement.classList.toggle("t-light", !dark);
  });
</script>

{#if store.s}
  {#if view === "panel"}
    <Panel s={store.s} />
  {:else if view === "tab"}
    <Tab s={store.s} />
  {:else if view === "pill"}
    <Pill s={store.s} />
  {/if}
{/if}
