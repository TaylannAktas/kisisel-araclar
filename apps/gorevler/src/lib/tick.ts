// Yumuşak "çıt" sesi (ASMR tapping gibi), Web Audio ile sentezleniyor.
// Çok kısa bir gürültü darbesi iki yoldan geçer:
//  - tahta: dar bir bantta birkaç ms tınlar, "çıt"ın tonu
//  - çıtırtı: daha geniş ve tiz bir bant, vuruşa netlik verir
// En sonda tizler hafifçe yumuşatılır ki ses batmasın.

export type Kind = "row" | "button";

// Tahta tınısının frekansı (Hz): satırlar biraz daha pes
const PITCH: Record<Kind, number> = { row: 2300, button: 3100 };

let noise: AudioBuffer | null = null;

function noiseBuffer(ctx: BaseAudioContext): AudioBuffer {
  if (noise && noise.sampleRate === ctx.sampleRate) return noise;
  const len = Math.floor(ctx.sampleRate * 0.02);
  noise = ctx.createBuffer(1, len, ctx.sampleRate);
  const d = noise.getChannelData(0);
  for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
  return noise;
}

function filter(ctx: BaseAudioContext, type: BiquadFilterType, f: number, q: number): BiquadFilterNode {
  const b = ctx.createBiquadFilter();
  b.type = type;
  b.frequency.value = f;
  b.Q.value = q;
  return b;
}

/** Bir "çıt" çalar. volume: genel ses. */
export function strike(ctx: BaseAudioContext, dest: AudioNode, kind: Kind, volume: number, at = ctx.currentTime) {
  // Her çıt biraz farklı olsun: ton ±%6, şiddet ±%15
  const f = PITCH[kind] * (0.94 + Math.random() * 0.12);
  const vel = volume * (0.85 + Math.random() * 0.3);

  const src = ctx.createBufferSource();
  src.buffer = noiseBuffer(ctx);
  src.playbackRate.value = 0.9 + Math.random() * 0.2;

  // Darbe: 0,2 ms'de açılıp 3 ms'de söner
  const hit = ctx.createGain();
  hit.gain.setValueAtTime(0, at);
  hit.gain.linearRampToValueAtTime(1, at + 0.0002);
  hit.gain.exponentialRampToValueAtTime(0.001, at + 0.003);
  hit.gain.linearRampToValueAtTime(0, at + 0.004);
  src.connect(hit);

  const soft = filter(ctx, "lowpass", 7000, 0.5);
  const out = ctx.createGain();
  out.gain.value = vel;
  soft.connect(out).connect(dest);

  // Tahta: dar bant, birkaç ms tınlar
  const wood = ctx.createGain();
  wood.gain.value = WOOD;
  hit.connect(filter(ctx, "bandpass", f, 18)).connect(wood).connect(soft);

  // Çıtırtı: geniş, tiz bant
  const crisp = ctx.createGain();
  crisp.gain.value = CRISP;
  hit.connect(filter(ctx, "highpass", 1800, 0.7)).connect(filter(ctx, "bandpass", f * 1.7, 1.2)).connect(crisp).connect(soft);

  src.start(at);
  src.stop(at + 0.02);
}

const WOOD = 8;
const CRISP = 0.5;
