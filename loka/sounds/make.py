#!/usr/bin/python3 -I
"""Make loka's UI sounds: one instrument, one key, timed to the motion they go with.

    loka/sounds/make.py            write every sound next to this file

These are the built-in set. Sounds you pick yourself go to ~/.local/share/rice/sounds/
with `rice-sound import` and win over these.

The design, after how Nintendo's sound teams work (Super Mario Galaxy, Mario Wonder,
Breath of the Wild, the Switch menu), in our own sounds:

- Sounds you can feel. Each strike has a body: a short, soft thump an octave under the
  note (a felt mallet on a wooden bar), then the tone, then a little air. Clicks you
  feel in the hand, not thin beeps.
- Effects and music are one thing. Every sound is the same instrument and every note is
  in one key (D major pentatonic: D E F# A B), so any two sounds that overlap are in
  harmony, never a clash.
- The note carries the value. The volume tick walks up the scale with the level
  (vol0 is low D, vol10 is high D), so you hear how loud it is before
  you hear the music, as coins and star bits climb in pitch.
- Call and response. A sound that asks something ends away from home (arm: a step up
  to E, "press again?"). Good news comes home to D (connect, charge). Losing something
  steps away from home and stays there (disconnect).
- Yes, no, on, off: the grammar of a game menu. A rising pair says yes (done: it worked;
  on), a falling one says no (off); denied is a dull step down, felt more than heard,
  never the sound of anything that worked. Recording counts in and out on three notes.
- One reward. complete (the focus timer) is the only fanfare: an arpeggio up to D that
  lands on a chord, the way a stage-clear jingle does; rare, so it may ring a second.
- Timed to the motion, not the press. The island moves on a spring (island.rs: response
  0.42 s, damping 0.82). The open sound's second note lands when the panel reaches its
  full size, computed from that spring; nothing rings past its motion.
- Heard many times, so never the same twice. The frequent sounds come in three takes
  (a few cents apart, a slightly different strike) that loka plays in turn.
- Restraint and priority. A sound exists only to tell you something you might not be
  looking at. Frequent sounds are the shortest and quietest; loka lets an important
  sound finish before a small one plays over it.
- For laptop speakers: notes between 587 Hz and 2.4 kHz, soft attacks, no hiss on top.
"""
import math
import sys
import wave
from pathlib import Path

import numpy as np

RATE = 48000
CENTS = 2 ** (1 / 1200)
# D major pentatonic, from D5 up: every note any sound uses
D5, E5, Fs5, A5, B5 = 587.33, 659.26, 739.99, 880.0, 987.77
D6, E6, Fs6, A6, B6, D7 = 1174.66, 1318.51, 1479.98, 1760.0, 1975.53, 2349.32
SCALE = [D5, E5, Fs5, A5, B5, D6, E6, Fs6, A6, B6, D7]   # 11 steps: volume 0 % .. 100 %

# island.rs: Spring::new(v, 0.42, 0.82)
RESPONSE, ZETA = 0.42, 0.82


def spring_reaches(frac):
    """Seconds until the island's spring first reaches `frac` of its move."""
    w = 2 * math.pi / RESPONSE
    wd = w * math.sqrt(1 - ZETA**2)
    t = np.arange(0, 1.0, 1 / RATE)
    x = 1 - np.exp(-ZETA * w * t) * (np.cos(wd * t) + ZETA / math.sqrt(1 - ZETA**2) * np.sin(wd * t))
    return float(t[np.argmax(x >= frac)])


class Take:
    """One performance: a small detune and strike difference, so repeats are not identical."""

    def __init__(self, n):
        self.cents = (0, -5, 6)[n % 3]
        self.hard = (1.0, 0.9, 1.08)[n % 3]
        self.seed = 17 + n


def lowpass(x, cutoff):
    spec = np.fft.rfft(x)
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.fft.irfft(spec / np.sqrt(1 + (f / cutoff) ** 4), len(x))


def strike(freq, length, take, ring=1.0):
    """One felt-mallet strike on a wooden-glass bar."""
    freq *= CENTS**take.cents
    t = np.arange(int(length * RATE)) / RATE
    tone = np.zeros_like(t)
    for ratio, amp, life in ((1.0, 1.0, 0.15), (2.76, 0.22 * take.hard, 0.04), (5.40, 0.06 * take.hard, 0.015)):
        f = freq * ratio
        if f < RATE / 2.4:
            tone += amp * np.sin(2 * np.pi * f * t) * np.exp(-t / (life * ring))
    # body: a thump an octave down whose pitch sags a little, gone in ~30 ms
    sag = freq / 2 * (1 - 0.12 * (1 - np.exp(-t / 0.012)))
    body = 0.55 * take.hard * np.sin(2 * np.pi * np.cumsum(sag) / RATE) * np.exp(-t / 0.022)
    # air: the mallet touching the bar, 4 ms of soft noise under 3.5 kHz
    rng = np.random.default_rng(take.seed + int(freq))
    air = lowpass(rng.standard_normal(len(t)), 3500) * 0.07 * take.hard * np.exp(-t / 0.004)
    return (tone + body + air) * np.minimum(1, t / 0.0015)


def phrase(notes, length, take, ring=1.0):
    """notes: (start seconds, frequency, gain)."""
    out = np.zeros(int(length * RATE))
    for start, f, g in notes:
        s = int(start * RATE)
        n = strike(f, length - start, take, ring)[: len(out) - s]
        out[s : s + len(n)] += g * n
    return out


def shutter(take):
    """Two dry blade clicks with a thump: a camera, not a note."""
    rng = np.random.default_rng(take.seed)
    out = np.zeros(int(0.15 * RATE))
    for at, centre, g in ((0.0, 3000, 1.0), (0.05, 1900, 0.75)):
        n = int(0.04 * RATE)
        t = np.arange(n) / RATE
        click = lowpass(rng.standard_normal(n), centre) * np.exp(-t / 0.006)
        click += 0.6 * np.sin(2 * np.pi * 220 * t) * np.exp(-t / 0.012)
        s = int(at * RATE)
        out[s : s + n] += g * click * np.minimum(1, t / 0.0004)
    return out


def finish(x, rms_db, fade=0.015):
    x = x - x.mean()
    k = min(len(x) // 3, int(fade * RATE))
    x[-k:] *= np.linspace(1, 0, k) ** 2
    # level by the loud part (where the sound is), so short and long sounds match
    loud = x[np.abs(x) > 0.1 * np.abs(x).max()]
    x *= 10 ** (rms_db / 20) / math.sqrt(float(np.mean(loud**2)))
    peak = np.abs(x).max()
    if peak > 10 ** (-3 / 20):
        x *= 10 ** (-3 / 20) / peak
    return x


def sounds():
    land = spring_reaches(0.9)  # the panel is (almost) open
    for n in range(3):
        k = Take(n)
        sfx = "" if n == 0 else f"-{n + 1}"
        yield "open" + sfx, finish(phrase([(0, A5, 0.75), (land * 0.5, D6, 1.0)], land * 0.5 + 0.15, k, 0.6), -30)
        yield "close" + sfx, finish(phrase([(0, D6, 0.75), (0.055, A5, 1.0)], 0.18, k, 0.5), -31)
        yield "notify" + sfx, finish(phrase([(0, Fs6, 0.85), (0.085, A6, 1.0), (0.17, D7, 0.55)], 0.52, k), -24)
        yield "connect" + sfx, finish(phrase([(0, A5, 0.85), (0.075, D6, 1.0)], 0.36, k), -25)
        yield "disconnect" + sfx, finish(phrase([(0, D6, 0.85), (0.075, A5, 1.0)], 0.36, k), -26)
        # what you did: yes, on, off (heard often, so takes too)
        yield "done" + sfx, finish(phrase([(0, A6, 0.7), (0.05, D7, 1.0)], 0.16, k, 0.45), -31)
        yield "on" + sfx, finish(phrase([(0, D6, 0.75), (0.05, A6, 1.0)], 0.15, k, 0.35), -31)
        yield "off" + sfx, finish(phrase([(0, A6, 0.75), (0.05, D6, 1.0)], 0.15, k, 0.35), -32)
    k = Take(0)
    # denied: a dull step down, its brightness taken off (a felt mallet on a damped bar)
    yield "denied", finish(lowpass(phrase([(0, E5, 1.0), (0.085, D5, 1.0)], 0.26, k, 0.35), 1400), -27)
    yield "recstart", finish(phrase([(0, D6, 0.7), (0.07, Fs6, 0.85), (0.14, A6, 1.0)], 0.34, k, 0.6), -27)
    yield "recstop", finish(phrase([(0, A6, 0.7), (0.07, Fs6, 0.85), (0.14, D6, 1.0)], 0.38, k, 0.7), -27)
    yield "complete", finish(phrase([(0, D6, 0.6), (0.09, Fs6, 0.7), (0.18, A6, 0.8), (0.27, D7, 1.0),
                                     (0.27, A6, 0.45), (0.27, Fs6, 0.35)], 1.1, k, 1.8), -23)
    # the volume walks the scale: one strike per tenth, very short and dry
    for i, f in enumerate(SCALE):
        yield f"vol{i}", finish(phrase([(0, f, 1.0)], 0.07, Take(i), 0.3), -30, fade=0.025)
    yield "tick", finish(phrase([(0, Fs6, 1.0)], 0.07, k, 0.3), -30, fade=0.025)
    yield "alert", finish(phrase([(0, A5, 1.0), (0.11, Fs5, 1.0), (0.33, A5, 1.0), (0.44, Fs5, 1.0)], 0.72, k), -21)
    yield "charge", finish(phrase([(0, D6, 0.65), (0.065, Fs6, 0.75), (0.13, A6, 0.85), (0.195, D7, 1.0)], 0.68, k, 1.4), -22)
    yield "arm", finish(phrase([(0, D6, 0.9), (0.085, E6, 1.0)], 0.24, k, 0.5), -27)
    yield "screenshot", finish(shutter(k), -25)


def write(path, x):
    pcm = (np.clip(x, -1, 1) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(pcm.tobytes())


def main():
    here = Path(__file__).resolve().parent
    made = set()
    for name, x in sounds():
        write(here / f"{name}.wav", x)
        made.add(f"{name}.wav")
    for old in here.glob("*.wav"):
        if old.name not in made:
            old.unlink()
    print(f"{len(made)} sounds, {sum((here / m).stat().st_size for m in made) // 1024} KiB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
