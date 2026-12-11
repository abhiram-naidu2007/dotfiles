#!/usr/bin/python3 -I
"""Make loka's UI sounds: one family, timed to the motion they go with.

    loka/sounds/make.py            write every <name>.wav next to this file

These are the built-in set. Sounds you pick yourself (Epidemic Sound or any other
library) go to ~/.local/share/rice/sounds/ with `rice-sound import` and win over these.

How the set is designed
- One material. Every sound is the same struck bar (a soft mallet on glass: partials
  at 1, 2.76 and 5.40 times the note, the high ones dying first), so they read as one
  system. Only pitch, rhythm and length change.
- Pitch direction is meaning. Up: open, connect, charge. Down: close, disconnect.
  Consonant steps (fourth, fifth, major triad) for good news; a falling minor third,
  repeated, for the one sound that needs you (alert).
- One key, D major, between 587 Hz and 2.3 kHz: laptop speakers cannot play much under
  300 Hz, and the ear is most sensitive at 2 to 4 kHz, so this is clear without shrill.
- Timed to the motion. The island moves on a spring (island.rs: response 0.42 s,
  damping 0.82). The open sound's second note lands when the panel first reaches its
  full size (computed below from the same spring), the close sound is as short as the
  fade, and nothing rings past the motion it belongs to.
- Loudness by how often a sound plays. tick, open and close are the quietest and
  shortest (you hear them all day); notify, connect, screenshot sit in the middle;
  charge and alert are the loudest. Levels are set by RMS, peaks stay under -3 dBFS.
- Soft attacks (2 ms) and fades: no clicks, nothing harsh at full volume.
"""
import math
import sys
import wave
from pathlib import Path

import numpy as np

RATE = 48000
D5, E5, Fs5, A5, B5 = 587.33, 659.26, 739.99, 880.0, 987.77
D6, E6, Fs6, A6, D7 = 1174.66, 1318.51, 1479.98, 1760.0, 2349.32

# island.rs: Spring::new(v, 0.42, 0.82)
RESPONSE, ZETA = 0.42, 0.82


def spring_reaches(frac):
    """Seconds until the island's spring first reaches `frac` of its move."""
    w = 2 * math.pi / RESPONSE
    wd = w * math.sqrt(1 - ZETA**2)
    t = np.arange(0, 1.0, 1 / RATE)
    x = 1 - np.exp(-ZETA * w * t) * (np.cos(wd * t) + ZETA / math.sqrt(1 - ZETA**2) * np.sin(wd * t))
    return float(t[np.argmax(x >= frac)])


def bar(freq, length, decay=1.0):
    """One soft strike on the glass bar."""
    t = np.arange(int(length * RATE)) / RATE
    out = np.zeros_like(t)
    for ratio, amp, life in ((1.0, 1.0, 0.16), (2.76, 0.32, 0.05), (5.40, 0.10, 0.018)):
        f = freq * ratio
        if f < RATE / 2.2:
            out += amp * np.sin(2 * np.pi * f * t) * np.exp(-t / (life * decay))
    # mallet: 3 ms of soft noise, gone before the tone is heard as a tone
    rng = np.random.default_rng(int(freq))
    out += 0.05 * rng.standard_normal(len(t)) * np.exp(-t / 0.003)
    attack = np.minimum(1, t / 0.002)
    return out * attack


def seq(notes, length, decay=1.0):
    """notes: (start seconds, frequency, gain)."""
    out = np.zeros(int(length * RATE))
    for start, f, g in notes:
        s = int(start * RATE)
        n = bar(f, length - start, decay)[: len(out) - s]
        out[s : s + len(n)] += g * n
    return out


def click(length, centre, seed):
    """A filtered noise tick (the shutter's blades)."""
    rng = np.random.default_rng(seed)
    n = rng.standard_normal(int(length * RATE))
    spec = np.fft.rfft(n)
    f = np.fft.rfftfreq(len(n), 1 / RATE)
    spec *= np.exp(-(((np.log2(np.maximum(f, 1) / centre)) / 0.8) ** 2))
    n = np.fft.irfft(spec, len(n))
    t = np.arange(len(n)) / RATE
    return n * np.exp(-t / 0.008) * np.minimum(1, t / 0.0005)


def finish(x, rms_db, fade=0.012):
    x = x - x.mean()
    k = int(fade * RATE)
    x[-k:] *= np.linspace(1, 0, k) ** 2
    # level by the loud part (where the sound is), so short and long sounds match
    loud = x[np.abs(x) > 0.1 * np.abs(x).max()]
    rms = math.sqrt(float(np.mean(loud**2)))
    x *= 10 ** (rms_db / 20) / rms
    peak = np.abs(x).max()
    if peak > 10 ** (-3 / 20):
        x *= 10 ** (-3 / 20) / peak
    return x


def sounds():
    land = spring_reaches(0.9)  # the panel is (almost) open
    yield "open", finish(seq([(0, A5, 0.8), (land * 0.5, D6, 1.0)], land * 0.5 + 0.16, 0.6), -30)
    yield "close", finish(seq([(0, D6, 0.8), (0.06, A5, 1.0)], 0.19, 0.5), -31)
    yield "tick", finish(seq([(0, Fs6, 1.0)], 0.06, 0.35), -29, fade=0.02)
    yield "notify", finish(seq([(0, D6, 0.9), (0.09, Fs6, 1.0), (0.18, A6, 0.7)], 0.55), -24)
    yield "alert", finish(seq([(0, A5, 1.0), (0.11, Fs5, 1.0), (0.34, A5, 1.0), (0.45, Fs5, 1.0)], 0.75), -21)
    yield "connect", finish(seq([(0, A5, 0.9), (0.08, E6, 1.0)], 0.38), -25)
    yield "disconnect", finish(seq([(0, E6, 0.9), (0.08, A5, 1.0)], 0.38), -26)
    yield "charge", finish(seq([(0, D6, 0.7), (0.07, Fs6, 0.8), (0.14, A6, 0.9), (0.21, D7, 1.0)], 0.7, 1.4), -22)
    shot = np.zeros(int(0.16 * RATE))
    a, b = click(0.05, 3500, 1), click(0.08, 2200, 2)
    shot[: len(a)] += a
    s = int(0.055 * RATE)
    shot[s : s + len(b)] += 0.8 * b
    yield "screenshot", finish(shot, -25)
    yield "arm", finish(seq([(0, D5, 1.0), (0.09, D5, 0.8)], 0.22, 0.5), -27)


def write(path, x):
    pcm = (np.clip(x, -1, 1) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(pcm.tobytes())


def main():
    here = Path(__file__).resolve().parent
    for name, x in sounds():
        write(here / f"{name}.wav", x)
        print(f"{name:11} {len(x) / RATE * 1000:4.0f} ms")
    return 0


if __name__ == "__main__":
    sys.exit(main())
