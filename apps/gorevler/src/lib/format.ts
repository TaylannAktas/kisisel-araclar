/** Geri sayım: 38:12 ya da 1:05:00 */
export function clock(ms: number): string {
  const sec = Math.ceil(ms / 1000);
  const h = Math.floor(sec / 3600);
  const m = Math.floor((sec % 3600) / 60);
  const s = sec % 60;
  const p = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${p(m)}:${p(s)}` : `${p(m)}:${p(s)}`;
}

/**
 * Kalan süre oranına (1 = hiç başlamadı, 0 = bitti) göre sayaç rengi.
 * Yarıya kadar null (temanın vurgu rengi kalır), yarıda sarı,
 * %10'a doğru kırmızıya kayar.
 */
export function urgencyColor(remainingRatio: number, dark: boolean): string | null {
  if (remainingRatio > 0.5) return null;
  const t = Math.min(1, Math.max(0, (0.5 - remainingRatio) / 0.4));
  const hue = Math.round(45 * (1 - t)); // 45 = sarı, 0 = kırmızı
  return dark ? `hsl(${hue} 90% 62%)` : `hsl(${hue} 85% ${42 + Math.round(4 * (1 - t))}%)`;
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
