// Composes the achievements' sounds (`apps/desktop/assets/sounds/success-*.wav`, `finale-*.wav`)
// from nothing but oscillators and noise, as 22 kHz mono WAV like the other clips. Run it after a
// change to a tune: `node scripts/achievement-sounds.mjs [folder]`. The same source gives the
// same files.

import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** Samples a second while composing, then in the file. */
const RATE = 44_100;
const FILE_RATE = RATE / 2;
const TAU = 2 * Math.PI;

/** Semitones above C0 of "C4", "F#5", "Bb3". */
function semitone(note) {
  const [, letter, accidental, octave] = /^([A-G])([#b]?)(\d)$/.exec(note);
  const shift = { "": 0, "#": 1, b: -1 }[accidental];
  return { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }[letter] + shift + 12 * Number(octave);
}

const pitch = (note) => 440 * 2 ** ((semitone(note) - semitone("A4")) / 12);

/** A repeatable source of noise in -1..1 (mulberry32). */
function noise(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 31 - 1;
  };
}

/** Rises over `attack` seconds, then dies away by 1/e every `decay` seconds. */
const strike = (t, attack, decay) => Math.min(1, t / attack) * Math.exp(-t / decay);

/** Rises, holds for `hold` seconds and lets go over `release`. */
function swell(t, attack, hold, release) {
  if (t < attack) return Math.sin((Math.PI / 2) * (t / attack)) ** 2;
  if (t < hold) return 1;
  return t < hold + release ? Math.cos((Math.PI / 2) * ((t - hold) / release)) ** 2 : 0;
}

// An instrument takes a frequency and gives the sample at `t` seconds into the note.

/** Struck glass: partials out of tune with each other, the high ones shorter. */
const glass = (decay) => (f) => {
  const partials = [[1, 1, 1], [2.003, 0.42, 0.7], [2.76, 0.28, 0.42], [5.4, 0.14, 0.2], [8.93, 0.06, 0.1]];
  return (t) => partials.reduce((sum, [ratio, level, life]) => sum + level * Math.sin(TAU * f * ratio * t) * strike(t, 0.002, decay * life), 0) * 0.55;
};

/** A church bell, with its hum an octave under and its minor third. */
const bell = (decay) => (f) => {
  const partials = [[0.5, 0.5, 1.3], [1, 0.8, 1], [1.19, 0.4, 0.7], [1.5, 0.28, 0.6], [2, 0.5, 0.5], [2.67, 0.2, 0.3], [4.1, 0.12, 0.16]];
  return (t) => partials.reduce((sum, [ratio, level, life]) => sum + level * Math.sin(TAU * f * ratio * t) * strike(t, 0.003, decay * life), 0) * 0.42;
};

/** A wooden bar: one round tone and the knock of the mallet. */
const marimba = (f) => (t) =>
  Math.sin(TAU * f * t) * strike(t, 0.002, 0.26) + 0.3 * Math.sin(TAU * f * 3.93 * t) * strike(t, 0.001, 0.05) + 0.1 * Math.sin(TAU * f * 9.2 * t) * strike(t, 0.001, 0.02);

/** A plucked string (Karplus-Strong). */
const harp = (f) => {
  const period = RATE / f;
  const line = new Float64Array(Math.ceil(period) + 2);
  const random = noise(Math.round(f * 97));
  let soft = 0;
  for (let i = 0; i < line.length; i++) line[i] = soft = 0.45 * random() + 0.55 * soft;
  let at = 0;
  let last = 0;
  return (t) => {
    const back = (at - period + line.length * 4) % line.length;
    const low = Math.floor(back);
    const value = line[low] + (line[(low + 1) % line.length] - line[low]) * (back - low);
    const next = 0.5 * (value + last) * 0.998;
    last = value;
    line[at] = next;
    at = (at + 1) % line.length;
    return value * 1.5 * Math.min(1, t / 0.001);
  };
};

/** A lute: pairs of gut strings, a hair apart, over a round wooden body. */
const lute = (f) => {
  const [one, two] = [harp(f), harp(f * 1.003)];
  let low = 0;
  return (t) => {
    low += 0.3 * (one(t) + 0.7 * two(t) - low);
    return (low + 0.25 * Math.sin(TAU * f * t) * strike(t, 0.003, 0.25)) * Math.exp(-t / 0.9);
  };
};

/** A small hand drum: the skin's pitch falls under the slap. */
const tabor = (f) => {
  const random = noise(7);
  let phase = 0;
  let slap = 0;
  return (t) => {
    phase += (TAU * f * (1 + 0.8 * Math.exp(-t / 0.02))) / RATE;
    slap += 0.2 * (random() - slap);
    return Math.sin(phase) * strike(t, 0.002, 0.16) + 1.2 * slap * strike(t, 0.001, 0.02);
  };
};

/** Brass: a saw whose overtones open with the breath. */
const brass = (hold) => (f) => (t) => {
  const breath = swell(t, 0.035, hold, 0.16);
  const open = 3 + 11 * breath * (0.75 + 0.25 * Math.exp(-t * 5));
  const vibrato = 0.0035 * Math.sin(TAU * 5.4 * t) * Math.min(1, t / 0.35);
  let sum = 0;
  for (let k = 1; k * f < 9_000 && k <= 16; k++) sum += (Math.sin(TAU * k * f * t + k * vibrato * 40) / k) * Math.exp(-Math.max(0, k - open) * 0.6);
  return sum * breath * 0.5;
};

/** A choir's "ah": three detuned voices through two formants. */
const choir = (hold, attack = 0.22) => (f) => {
  const voices = [0.9965, 1, 1.0038];
  const weight = (hz) => 0.2 + Math.exp(-(((hz - 750) / 300) ** 2)) + 0.6 * Math.exp(-(((hz - 1_250) / 320) ** 2)) + 0.15 * Math.exp(-(((hz - 2_900) / 600) ** 2));
  return (t) => {
    let sum = 0;
    for (const [v, detune] of voices.entries()) {
      const wobble = 0.6 * Math.sin(TAU * (4.6 + 0.5 * v) * t + v);
      for (let k = 1; k <= 14 && k * f < 5_000; k++) sum += (weight(k * f) * Math.sin(TAU * k * f * detune * t + k * 0.05 * wobble)) / k;
    }
    return sum * swell(t, attack, hold, 0.7) * 0.26;
  };
};

/** A games console's pulse wave, band-limited. */
const pulse = (hold, duty = 0.25) => (f) => (t) => {
  let sum = 0;
  for (let k = 1; k * f < 10_000; k++) sum += (Math.sin(Math.PI * k * duty) / k) * Math.cos(TAU * k * f * t);
  return sum * Math.min(1, t / 0.002) * (t < hold ? 1 - 0.35 * (t / hold) : 0.65 * Math.exp(-(t - hold) / 0.05)) * 0.6;
};

/** A kettledrum: the pitch settles as the skin does. */
const timpani = (f) => {
  const random = noise(11);
  return (t) => Math.sin(TAU * (f * t + 1.2 * (1 - Math.exp(-t * 26)))) * strike(t, 0.002, 0.5) + 0.4 * Math.sin(TAU * f * 1.5 * t) * strike(t, 0.002, 0.28) + 0.2 * random() * strike(t, 0.001, 0.02);
};

/** Cymbal-like air, without a pitch: `f` is how bright it is. */
const air = (attack, decay) => (f) => {
  const random = noise(29);
  let low = 0;
  const pass = 1 - Math.exp((-TAU * f) / RATE);
  return (t) => {
    const white = random();
    low += pass * (white - low);
    return (white - low) * (t < attack ? (t / attack) ** 2 : Math.exp(-(t - attack) / decay));
  };
};

/** The level (RMS) of the loudest tenth of a second. */
function loudestTenth(samples) {
  const window = FILE_RATE / 10;
  let loudest = 1e-9;
  for (let from = 0; from < samples.length; from += window) {
    const part = samples.subarray(from, from + window);
    loudest = Math.max(loudest, Math.sqrt(part.reduce((sum, sample) => sum + sample * sample, 0) / window));
  }
  return loudest;
}

class Tune {
  constructor(seconds) {
    this.dry = new Float64Array(Math.round(seconds * RATE));
  }

  /** `notes` (one, or a chord) from `at` seconds on. */
  play(instrument, notes, at, level = 1, seconds = 4) {
    for (const note of [notes].flat()) {
      const voice = instrument(typeof note === "number" ? note : pitch(note));
      const from = Math.round(at * RATE);
      const to = Math.min(this.dry.length, from + Math.round(seconds * RATE));
      for (let i = from; i < to; i++) this.dry[i] += level * voice((i - from) / RATE);
    }
    return this;
  }

  /** `notes` one after the other, `step` seconds apart, from `levels[0]` to `levels[1]`. */
  run(instrument, notes, at, step, levels = [1, 1]) {
    notes.forEach((note, i) => this.play(instrument, note, at + i * step, levels[0] + ((levels[1] - levels[0]) * i) / Math.max(1, notes.length - 1)));
    return this;
  }

  /** With the sound of a room added: four combs and two all-passes (Schroeder). */
  room(wet, decay) {
    const send = this.dry;
    const sum = new Float64Array(send.length);
    for (const delay of [1_557, 1_617, 1_491, 1_422]) {
      const line = new Float64Array(delay);
      const back = 10 ** ((-3 * delay) / RATE / decay);
      let soft = 0;
      for (let i = 0; i < send.length; i++) {
        const out = line[i % delay];
        soft = out * 0.72 + soft * 0.28;
        line[i % delay] = send[i] + soft * back;
        sum[i] += out / 4;
      }
    }
    for (const delay of [225, 556]) {
      const line = new Float64Array(delay);
      for (let i = 0; i < sum.length; i++) {
        const held = line[i % delay];
        const value = sum[i] + held * 0.5;
        line[i % delay] = value;
        sum[i] = held - value * 0.5;
      }
    }
    this.dry = send.map((sample, i) => sample + wet * sum[i]);
    return this;
  }

  /** The file: halved to its rate behind a low-pass, as loud as `loudness` at its loudest, its end faded. */
  wav(loudness) {
    const taps = 31;
    const kernel = Array.from({ length: taps }, (_, i) => {
      const x = i - (taps - 1) / 2;
      const sinc = x === 0 ? 0.46 : Math.sin(Math.PI * 0.46 * x) / (Math.PI * x);
      return sinc * (0.54 - 0.46 * Math.cos((TAU * i) / (taps - 1)));
    });
    const length = Math.floor(this.dry.length / 2);
    const samples = Float64Array.from({ length }, (_, i) => kernel.reduce((sum, k, j) => sum + k * (this.dry[2 * i + j - (taps - 1) / 2] ?? 0), 0));
    const gain = loudness / loudestTenth(samples);
    const fade = Math.round(0.3 * FILE_RATE);
    const file = Buffer.alloc(44 + 2 * length);
    file.write("RIFF", 0);
    file.writeUInt32LE(36 + 2 * length, 4);
    file.write("WAVEfmt ", 8);
    file.writeUInt32LE(16, 16);
    file.writeUInt16LE(1, 20);
    file.writeUInt16LE(1, 22);
    file.writeUInt32LE(FILE_RATE, 24);
    file.writeUInt32LE(2 * FILE_RATE, 28);
    file.writeUInt16LE(2, 32);
    file.writeUInt16LE(16, 34);
    file.write("data", 36);
    file.writeUInt32LE(2 * length, 40);
    samples.forEach((sample, i) => {
      // A soft knee: a peak bends rather than clips.
      file.writeInt16LE(Math.round(32_767 * Math.tanh(gain * sample) * Math.min(1, (length - 1 - i) / fade)), 44 + 2 * i);
    });
    return file;
  }
}

/** `note`, or each of `notes`, `steps` semitones up, as frequencies. */
const up = (notes, steps) => (Array.isArray(notes) ? notes.map((note) => up(note, steps)) : pitch(notes) * 2 ** (steps / 12));

/**
 * What tells a branch's achievements apart (`Branch::key`): the same tune `shift` semitones up, and
 * a light touch `add`ed after its last chord. `at` is when, `on` a note so many semitones over the
 * chord's root. `third` is the chord's, so many semitones from the major one.
 */
const BRANCHES = {
  /** Two more steps up. */
  start: { shift: 0, add: (tune, at, on) => tune.run(lute, [on(12), on(16)], at, 0.1, [0.34, 0.3]) },
  /** The chord once more, spread out. */
  context: { shift: -2, add: (tune, at, on) => tune.run(harp, [on(0), on(4), on(7), on(12)], at, 0.07, [0.38, 0.5]) },
  /** A call, answered. */
  agents: { shift: 2, add: (tune, at, on) => tune.play(lute, on(7), at, 0.36).play(lute, on(12), at + 0.17, 0.32) },
  /** Two quick knocks on wood. */
  code: { shift: -1, add: (tune, at, on) => tune.run(marimba, [on(12), on(7)], at, 0.09, [0.26, 0.22]) },
  /** A glint of glass. */
  workshop: { shift: 3, add: (tune, at, on) => tune.run(glass(0.35), [on(12), on(19)], at, 0.08, [0.36, 0.28]) },
  /** Two more steps of the drum. */
  endurance: { shift: -3, add: (tune, at) => tune.run(tabor, [95, 80], at, 0.15, [0.28, 0.34]) },
  /** A blip of the console. */
  meanwhile: { shift: 1, add: (tune, at, on) => tune.run(pulse(0.05, 0.5), [on(12), on(16), on(19)], at, 0.07, [0.4, 0.32]) },
  /** A minor chord, and a bell far off. */
  secrets: { shift: 0, third: -1, add: (tune, at, on) => tune.play(bell(0.5), on(7), at, 0.36) },
};
const PLAIN = { shift: 0, add: (tune) => tune };

/** Tavern: a lute's run up to its chord, a hand drum under both. */
const tavern = ({ shift, third = 0, add }) => () => {
  const tune = new Tune(1.9)
    .play(tabor, 95, 0, 0.7)
    .run(lute, up(["D3", "A3", "D4", "F4"], shift), 0, 0.085, [0.8, 0.9])
    .play(lute, [...up(["G3", "D4", "G4"], shift), up("B4", shift + third)], 0.38, 0.6)
    .play(tabor, 95, 0.38, 0.8);
  return add(tune, 0.6, (steps) => up("G4", shift + steps + (steps % 12 === 4 ? third : 0))).room(0.2, 0.9);
};

/** Fanfare: a call of brass, drums, and the chord it calls for. */
const fanfare = ({ shift, third = 0, add }) => () => {
  const tune = new Tune(3.3)
    .run(brass(0.07), Array(3).fill(up(["G4", "D4"], shift)), 0, 0.125, [0.5, 0.65])
    .play(brass(0.24), [...up(["C5", "G4"], shift), up("E4", shift + third), up("C4", shift)], 0.375, 0.6)
    .play(brass(0.2), up(["Bb4", "F4", "D4", "Bb3"], shift), 0.72, 0.6)
    .play(brass(1.1), [...up(["C5", "G4"], shift), up("E5", shift + third), ...up(["C4", "C3"], shift)], 1.02, 0.6)
    .run(timpani, up(["G2", "G2", "G2", "C3"], shift), 0, 0.125, [0.4, 0.8])
    .play(timpani, up("Bb2", shift), 0.72, 0.7).play(timpani, up("C2", shift), 1.02, 1.1)
    .play(air(0.01, 0.6), 6_000, 1.02, 0.3)
    .run(glass(0.5), [up("C6", shift), up("E6", shift + third), ...up(["G6", "C7"], shift)], 1.12, 0.09, [0.4, 0.25]);
  return add(tune, 2.3, (steps) => up("C5", shift + steps + (steps % 12 === 4 ? third : 0))).room(0.34, 1.8);
};

/** Tune `id`, then the one of each branch. */
const ofBranches = (id, compose) => ({
  [id]: compose(PLAIN),
  ...Object.fromEntries(Object.entries(BRANCHES).map(([branch, change]) => [`${id}-${branch}`, compose(change)])),
});

/** How loud a sound is, next to the other clips' 0.02 (a tap) to 0.14 (an alert). */
const LOUDNESS = { success: 0.085, finale: 0.12 };

const TUNES = {
  // One achievement: a second or so, over before it is in the way.

  /** Crystal: an open fifth of glass, and its sparkle. */
  "success-01": () =>
    new Tune(1.5).play(glass(0.5), "E5", 0, 0.8).play(glass(0.6), "B5", 0.09, 0.9).play(glass(0.7), "E6", 0.18, 0.8).run(glass(0.22), ["G#6", "B6", "E7"], 0.27, 0.055, [0.3, 0.16]).room(0.3, 1.2),
  /** Spark: a quick climb on wooden bars that lands on glass. */
  "success-02": () => new Tune(1.3).run(marimba, ["C5", "E5", "G5", "C6"], 0, 0.065, [0.6, 0.85]).play(marimba, ["E6"], 0.26, 0.9).play(glass(0.5), ["C6", "G6"], 0.26, 0.4).room(0.24, 0.9),
  /** Arcade: three steps up on an old console, and an echo of the last. */
  "success-03": () => new Tune(0.95).play(pulse(0.06), "D5", 0, 0.6).play(pulse(0.06), "A5", 0.075, 0.65).play(pulse(0.2, 0.5), "D6", 0.15, 0.6).play(pulse(0.1), "F#6", 0.23, 0.5).play(pulse(0.1), "F#6", 0.42, 0.14).room(0.08, 0.4),
  /** Harp: a run of strings up to a held major ninth. */
  "success-04": () => new Tune(1.8).run(harp, ["G4", "B4", "D5", "F#5", "A5", "D6"], 0, 0.05, [0.6, 0.95]).play(glass(0.6), ["D6", "A6"], 0.3, 0.22).room(0.32, 1.4),
  /** Quest: two short chords of brass, a bell over the second. */
  "success-05": () => new Tune(1.5).play(brass(0.09), ["G3", "D4", "G4", "B4"], 0, 0.5).play(brass(0.42), ["C4", "G4", "C5", "E5"], 0.17, 0.62).play(glass(0.6), ["C6", "G6"], 0.18, 0.3).play(timpani, "C3", 0.17, 0.5).room(0.3, 1.3),
  ...ofBranches("success-06", tavern),

  // The last achievement of a branch: longer, and unmistakable.

  ...ofBranches("finale-01", fanfare),
  /** Apotheosis: a harp opens on a choir that rises to its chord. */
  "finale-02": () =>
    new Tune(4.4)
      .run(harp, ["F3", "C4", "F4", "A4", "C5", "F5", "A5"], 0, 0.055, [0.5, 0.8])
      .play(choir(0.5), ["F3", "C4", "A4", "F4"], 0.05, 0.42)
      .play(choir(0.4, 0.12), ["G3", "D4", "B4", "G4"], 0.72, 0.48)
      .run(harp, ["G4", "B4", "D5", "G5", "B5"], 0.72, 0.05, [0.5, 0.7])
      .play(choir(1.5, 0.12), ["C3", "G3", "E4", "C5", "G4"], 1.3, 0.55)
      .run(harp, ["C4", "E4", "G4", "C5", "E5", "G5", "C6", "E6"], 1.3, 0.05, [0.6, 0.9])
      .play(glass(1), ["C6", "E6", "G6"], 1.72, 0.3)
      .play(timpani, "C2", 1.3, 0.7)
      .room(0.45, 2.4),
  /** High score: the console's whole victory tune. */
  "finale-03": () => {
    const lead = [["D5", 0], ["F#5", 1], ["A5", 2], ["D6", 3], ["A5", 5], ["D6", 6], ["E6", 8], ["C#6", 9], ["E6", 10], ["F#6", 12]];
    const bass = [["D3", 0], ["D3", 2], ["D3", 4], ["D3", 6], ["A2", 8], ["A2", 10], ["D3", 12], ["D2", 14]];
    const tune = new Tune(2);
    for (const [note, at] of lead) tune.play(pulse(at === 12 ? 0.7 : 0.07), note, at * 0.085, 0.55);
    for (const [note, at] of bass) tune.play(pulse(0.1, 0.5), note, at * 0.085, 0.5);
    for (const at of [0, 4, 8, 12]) tune.play(air(0.001, 0.03), 5_000, at * 0.085, 0.3);
    return tune.run(pulse(0.03, 0.125), ["D6", "F#6", "A6", "D7", "A6", "F#6", "D7", "A6"], 1.1, 0.06, [0.3, 0.08]).room(0.1, 0.6);
  },
  /** Carillon: every bell of the tower, the lowest last. */
  "finale-04": () =>
    new Tune(4.2)
      .run(bell(0.9), ["G5", "E5", "A5", "D5", "G5", "B5"], 0, 0.15, [0.5, 0.7])
      .play(bell(1.6), ["C4", "G4", "E5", "C6"], 0.95, 0.75)
      .play(bell(2.4), "C3", 0.95, 1)
      .run(glass(0.7), ["E6", "G6", "C7"], 1.15, 0.11, [0.3, 0.2])
      .play(air(0.02, 0.9), 7_000, 0.95, 0.14)
      .room(0.4, 2.6),
};

const here = path.dirname(fileURLToPath(import.meta.url));
const folder = process.argv[2] ?? path.join(here, "../apps/desktop/assets/sounds");
mkdirSync(folder, { recursive: true });
for (const [id, compose] of Object.entries(TUNES)) writeFileSync(path.join(folder, `${id}.wav`), compose().wav(LOUDNESS[id.split("-")[0]]));
