export type Status = "idle" | "running" | "paused" | "expired" | "done";
export type Theme = "system" | "light" | "dark";

export interface Task {
  id: string;
  title: string;
  desc: string;
  durationMin: number;
  /** Daha önce çalışılan süre (ms). */
  elapsedMs: number;
  /** Görev çalışıyorsa bu oturumun başladığı an (epoch ms). */
  startedAt: number | null;
  status: Status;
  /** Dün bitmediği için bugüne aktarıldı. */
  carried: boolean;
  createdAt: number;
  updatedAt: number;
}

export interface AppState {
  version: number;
  day: string;
  tasks: Task[];
  currentId: string | null;
  theme: Theme;
  panelOpen: boolean;
  /** Kenar kartının yeri; y kartın ortasının ekran yüksekliğine oranı. */
  tab: { side: Side; y: number };
  /** Aktif görev kartı elle taşındıysa ortası (fiziksel piksel); yoksa görev çubuğunda. */
  pill: { x: number; y: number } | null;
}

export type Side = "left" | "right";

export type Action =
  | { type: "add"; title: string; desc: string; durationMin: number }
  | { type: "update"; id: string; title: string; desc: string; durationMin: number }
  | { type: "delete"; id: string }
  | { type: "restore"; task: Task; index: number }
  | { type: "toggle"; id: string }
  | { type: "complete"; id: string }
  | { type: "extend"; id: string; minutes: number }
  | { type: "move"; from: number; to: number }
  | { type: "setTheme"; theme: Theme }
  | { type: "setPanelOpen"; open: boolean };
