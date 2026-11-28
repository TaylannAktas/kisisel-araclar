import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Action, AppState, Task } from "./types";

export const store = $state<{ s: AppState | null; now: number; systemDark: boolean }>({
  s: null,
  now: Date.now(),
  systemDark: false,
});

export async function init() {
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  store.systemDark = media.matches;
  media.addEventListener("change", (e) => (store.systemDark = e.matches));

  await listen<AppState>("state", (e) => {
    store.s = e.payload;
  });
  store.s = await invoke<AppState>("get_state");

  // Sayaç ekranı saniye başlarında güncellensin.
  const tick = () => {
    store.now = Date.now();
    setTimeout(tick, 1000 - (store.now % 1000) + 5);
  };
  tick();
}

export async function act(action: Action) {
  store.s = await invoke<AppState>("act", { action });
}

export function remainingMs(t: Task, now: number): number {
  const live = t.status === "running" && t.startedAt != null ? Math.max(0, now - t.startedAt) : 0;
  return Math.max(0, t.durationMin * 60_000 - t.elapsedMs - live);
}

export function progress(t: Task, now: number): number {
  const total = t.durationMin * 60_000;
  return total ? 1 - remainingMs(t, now) / total : 0;
}

export function currentTask(s: AppState): Task | undefined {
  return (
    s.tasks.find((t) => t.status === "running") ??
    s.tasks.find((t) => t.id === s.currentId && t.status !== "done")
  );
}

export function isDark(s: AppState | null): boolean {
  if (!s || s.theme === "system") return store.systemDark;
  return s.theme === "dark";
}
