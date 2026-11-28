/** Geri sayım: 38:12 ya da 1:05:00 */
export function clock(ms: number): string {
  const sec = Math.ceil(ms / 1000);
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = sec % 60;
  const p = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${p(m)}:${p(s)}` : `${p(m)}:${p(s)}`;
}

/** Süre etiketi: 45 dk, 1 sa, 1 sa 30 dk */
export function duration(min: number): string {
  if (min < 60) return `${min} dk`;
  const h = Math.floor(min / 60);
  const m = min % 60;
  return m ? `${h} sa ${m} dk` : `${h} sa`;
}

/** 28 Kasım Cumartesi */
export function dayLabel(day: string): string {
  const d = new Date(`${day}T00:00:00`);
  if (Number.isNaN(d.getTime())) return day;
  const date = new Intl.DateTimeFormat("tr-TR", { day: "numeric", month: "long" }).format(d);
  const weekday = new Intl.DateTimeFormat("tr-TR", { weekday: "long" }).format(d);
  return `${date} ${weekday}`;
}
