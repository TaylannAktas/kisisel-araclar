// Fareyle gezinirken çıkan yumuşak "çıt" sesleri (bkz. tick.ts). Ses dosyası yok,
// Web Audio ile o an sentezleniyor. Açık/kapalı durumu bu bilgisayarda saklanır.

import { strike, type Kind } from "./tick";

const KEY = "gorevler.ses";

export const sound = $state({ on: localStorage.getItem(KEY) !== "0" });

export function toggleSound() {
  sound.on = !sound.on;
  localStorage.setItem(KEY, sound.on ? "1" : "0");
  if (sound.on) tok("button");
}

let ctx: AudioContext | null = null;
let last = 0;

/** row: görev satırı (biraz daha pes çıt); button: buton (daha ince çıt). */
export function tok(kind: Kind) {
  if (!sound.on) return;
  const t0 = performance.now();
  if (t0 - last < 45) return; // hızlı geçişlerde üst üste binmesin
  last = t0;

  const c = warm();
  // 10 ms ileriye planla: ses motoru ~3 ms'lik bloklarla çalışıyor, "şimdi"ye planlanan
  // çok kısa bir zarf motora ulaştığında geçmişte kalıp hiç duyulmuyor.
  strike(c, c.destination, kind, VOLUME[kind], c.currentTime + 0.01);
}

/** Ses bağlamını hazırla. Aygıtın açılması biraz sürdüğü için fare panele girer girmez çağrılır,
 * yoksa açılıştan sonraki ilk sesler kaybolabiliyor. */
function warm(): AudioContext {
  ctx ??= new AudioContext();
  if (ctx.state === "suspended") ctx.resume();
  return ctx;
}

// Tepe değer ~0,2 olacak şekilde ayarlandı
const VOLUME: Record<Kind, number> = { row: 0.6, button: 0.5 };

/** Panelde imleç yeni bir satıra ya da butona girdiğinde ses çal (olay yetkisi). */
export function hoverSound(root: HTMLElement) {
  let curRow: Element | null = null;
  let curBtn: Element | null = null;
  const over = (e: PointerEvent) => {
    const el = e.target as Element;
    const row = el.closest("li.row");
    let btn: HTMLButtonElement | null = el.closest("button");
    // Satırın gövdesi de bir buton; onu satırın kendisi say.
    if (btn && (btn.disabled || btn.classList.contains("main"))) btn = null;

    const rowChanged = row !== curRow;
    const btnChanged = btn !== curBtn;
    curRow = row;
    curBtn = btn;
    if (rowChanged && row) tok("row");
    else if (btnChanged && btn) tok("button");
  };
  const enter = () => sound.on && warm();
  const leave = () => (curRow = curBtn = null);
  root.addEventListener("pointerenter", enter);
  root.addEventListener("pointerover", over);
  root.addEventListener("pointerleave", leave);
  return () => {
    root.removeEventListener("pointerenter", enter);
    root.removeEventListener("pointerover", over);
    root.removeEventListener("pointerleave", leave);
  };
}
