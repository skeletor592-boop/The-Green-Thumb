#!/usr/bin/env python3
"""The music of the trailer of The Green Thumb, and the sounds in it: made here, note by note.

    python3 games/sill/trailer/music.py out.wav

120 beats in a minute, so a beat is half a second, and every cut of `games/sill/src/trailer.rs` is on one.
"""
import sys
import wave
import numpy as np

RATE = 48000
BEAT = RATE // 2
# Where the parts begin, in beats.
DROP, BREAK, ROLL, AGAIN, END, LAST = 16, 80, 92, 96, 108, 122
CUTS = [16, 22, 26, 32, 35, 40, 48, 52, 60, 64, 68, 72, 76, 80, 88, 96, 104, 108]
# G, D, E minor, C: a bar of four beats each. The bass, and what lies over it.
CHORDS = [(43, [55, 59, 62, 66]), (38, [54, 57, 62, 64]), (40, [55, 59, 62, 64]), (36, [55, 60, 62, 64])]
dice = np.random.default_rng(7)
long = LAST * BEAT + RATE


def hertz(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def times(beats):
    return np.arange(int(beats * BEAT)) / RATE


def low(x, cut):
    """Takes off what is higher than so many hertz, gently."""
    f = np.fft.rfft(x)
    at = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.fft.irfft(f / (1 + (at / cut) ** 4), len(x))


def high(x, cut):
    return x - low(x, cut)


class Track:
    def __init__(self):
        self.x = np.zeros((long, 2))

    def add(self, beat, sound, loud=1.0, side=0.0):
        at = int(beat * BEAT)
        n = min(len(sound), long - at)
        self.x[at:at + n, 0] += sound[:n] * loud * (1 - max(side, 0))
        self.x[at:at + n, 1] += sound[:n] * loud * (1 + min(side, 0))


def bell(note, beats, soft=1.0):
    """A wooden bar that is struck, as of a kalimba."""
    t, f = times(beats), hertz(note)
    x = np.sin(2 * np.pi * f * t) * np.exp(-t * 4.5) + 0.35 * soft * np.sin(2 * np.pi * f * 3.93 * t) * np.exp(-t * 16) + 0.12 * soft * np.sin(2 * np.pi * f * 2 * t) * np.exp(-t * 7)
    x[:96] *= np.linspace(0, 1, 96)
    x[-480:] *= np.linspace(1, 0, 480)
    return x


def pad(notes, beats, bright):
    t = times(beats)
    x = np.zeros((len(t), 2))
    for note in notes:
        for k, off in enumerate((-0.07, 0.0, 0.08)):
            phase = hertz(note + off) * t + dice.random()
            saw = 2 * (phase % 1) - 1
            x[:, 0] += saw * (1.0, 0.7, 0.4)[k]
            x[:, 1] += saw * (0.4, 0.7, 1.0)[k]
    x = np.stack([low(x[:, i], bright) for i in (0, 1)], 1) / len(notes)
    ease = np.minimum(1, np.minimum(t / 0.12, (t[-1] - t) / 0.12))
    return x * ease[:, None]


def bass(note, beats):
    t, f = times(beats), hertz(note)
    x = np.sin(2 * np.pi * f * t) + 0.45 * np.tanh(3 * np.sin(2 * np.pi * f * t)) + 0.2 * np.sin(4 * np.pi * f * t)
    return x * np.minimum(1, t / 0.006) * np.minimum(1, (t[-1] - t) / 0.03) * np.exp(-t * 1.4)


def kick():
    t = times(0.7)
    x = np.sin(2 * np.pi * (48 * t + 26 * (1 - np.exp(-t * 28)) / 5)) * np.exp(-t * 9)
    return x * np.minimum(1, t / 0.001) + 0.15 * dice.standard_normal(len(t)) * np.exp(-t * 500)


def clap():
    t = times(0.5)
    x = high(low(dice.standard_normal(len(t)), 6500), 900)
    return x * sum(np.where(t >= s, np.exp(-(t - s) * k), 0) for s, k in ((0, 160), (0.011, 160), (0.022, 24))) * 0.5


def hat(open_=False):
    t = times(0.4 if open_ else 0.14)
    return high(dice.standard_normal(len(t)), 7500) * np.exp(-t * (16 if open_ else 60)) * 0.35


def whoosh(beats, up=True):
    t = times(beats)
    k = t / t[-1]
    noise = dice.standard_normal(len(t))
    dark, bright = low(noise, 500), high(low(noise, 7000), 900)
    k = k if up else 1 - k
    return (dark * (1 - k) + bright * k) * k ** 2.2


def boom():
    t = times(4)
    return np.sin(2 * np.pi * (34 * t + 9 * (1 - np.exp(-t * 7)))) * np.exp(-t * 1.6) + 0.25 * low(dice.standard_normal(len(t)), 1600) * np.exp(-t * 4)


def pop(note):
    t = times(0.2)
    f = hertz(note)
    return np.sin(2 * np.pi * (f * t + f * 0.02 * np.exp(-t * 60))) * np.exp(-t * 38) * np.minimum(1, t / 0.002)


def echo(x, beats, back):
    """What comes back from the walls, from the other side each time."""
    out, step = x.copy(), int(beats * BEAT)
    for i in range(1, 6):
        late = np.zeros_like(x)
        late[step * i:] = x[:-step * i, ::-1] if i % 2 else x[:-step * i]
        out += late * back ** i
    return out


def room(x):
    n = int(RATE * 1.9)
    t = np.arange(n) / RATE
    size = 1 << (len(x) + n).bit_length()
    out = np.zeros_like(x)
    for i in (0, 1):
        tail = low(dice.standard_normal(n), 5200) * np.exp(-t * 3.4)
        tail /= np.sqrt((tail ** 2).sum())
        out[:, i] = np.fft.irfft(np.fft.rfft(x[:, i], size) * np.fft.rfft(tail, size), size)[:len(x)]
    return out


def main(out):
    plucks, pads, basses, drums, more = Track(), Track(), Track(), Track(), Track()
    full = lambda b: DROP <= b < BREAK or AGAIN <= b < END
    # What is sung by the bells: over eight bars, and then again.
    tune = [(0, 74), (1.5, 71), (2, 74), (3, 78), (4, 76), (5.5, 74), (6, 69), (8, 71), (9.5, 74), (10, 79), (11, 78), (12, 76), (13, 74), (14, 72), (15, 74)]
    for bar in range(LAST // 4 + 1):
        root, notes = CHORDS[bar % 4]
        beat = bar * 4
        if beat >= END + 8:
            root, notes = CHORDS[0]
        if beat < LAST - 2:
            on = full(beat)
            pads.x[beat * BEAT:beat * BEAT + int(4.1 * BEAT)][:] += pad(notes, 4.1, 2600 if on else 900 + 30 * min(beat, 16))[:max(0, min(int(4.1 * BEAT), long - beat * BEAT))] * (0.30 if on else 0.24)
        # An arpeggio, denser when it is loud.
        if beat < END + 8:
            order = [0, 2, 1, 3, 2, 3, 1, 2]
            for i in range(8):
                if not on and i % 2 and beat >= 8:
                    pass
                elif beat < 8 and i % 2:
                    continue
                plucks.add(beat + i * 0.5, bell(notes[order[i]] + 12, 2, 1.0 if on else 0.5), 0.15 if on else 0.2, 0.5 if i % 2 else -0.5)
        if on:
            for at, up, much in ((0, 0, 1), (0.75, 0, 0.7), (1.5, 12, 0.7), (2, 0, 1), (2.75, 0, 0.7), (3.5, 7, 0.75)):
                basses.add(beat + at, bass(root + up, 0.7), 0.34 * much)
        elif beat >= 8:
            basses.add(beat, bass(root, 3.8), 0.2)
    for start in (DROP, 32, 48, 64, AGAIN):
        for at, note in tune:
            if start + at < (END if start == AGAIN else BREAK):
                plucks.add(start + at, bell(note + (12 if start in (48, AGAIN) else 0), 3), 0.26)
                if start in (48, AGAIN):
                    plucks.add(start + at, bell(note, 3), 0.16)
    for at, note in ((0, 74), (2, 71), (4, 69), (6, 66), (8, 67)):
        plucks.add(BREAK + at, bell(note + 12, 4, 0.4), 0.26)
    for at, note in ((0, 79), (0.5, 83), (1, 86), (2, 91)):
        plucks.add(END + at, bell(note, 6), 0.26)
    # The drums, and how everything else makes way for the kick.
    way = np.ones(long)
    dip = 1 - 0.62 * np.exp(-times(0.9) * 9)
    drum, slap, tick, ring = kick(), clap(), hat(), hat(True)
    for beat in range(DROP, END):
        if not full(beat):
            continue
        drums.add(beat, drum, 0.62)
        way[beat * BEAT:beat * BEAT + len(dip)] = np.minimum(way[beat * BEAT:beat * BEAT + len(dip)], dip)
        if beat % 2:
            drums.add(beat, slap, 0.42, 0.1)
        for k in range(4):
            drums.add(beat + k * 0.25, ring if k == 2 else tick, (0.22, 0.16, 0.30, 0.16)[k], 0.25)
    for i in range(32):
        drums.add(AGAIN - 4 + i / 8, slap, 0.05 + 0.24 * (i / 32) ** 2)
    # Into the loud parts, and at every cut.
    more.add(DROP - 6, whoosh(6), 0.34)
    more.add(AGAIN - 6, whoosh(6), 0.34)
    for at in (DROP, AGAIN, END):
        more.add(at, boom(), 0.5)
        more.add(at, whoosh(3, False), 0.16)
    for i, cut in enumerate(CUTS):
        more.add(cut - 0.75, whoosh(0.75), 0.13, 0.4 if i % 2 else -0.4)
    # Things that grow: one after the other, higher and higher.
    scale = [67, 69, 71, 74, 76, 79, 81, 83, 86, 88]
    for start, over, many in ((9.8, 5.5, 7), (16, 3, 12), (22, 2, 9), (26, 3, 12), (96, 7.6, 16)):
        for i in range(many):
            more.add(start + over * i / many, pop(scale[i * len(scale) // many] + 12), 0.10, (i % 3 - 1) * 0.6)
    x = echo(plucks.x, 0.75, 0.34) * way[:, None] ** 0.4 + pads.x * way[:, None] + basses.x * way[:, None]
    x = x + drums.x + more.x + 0.16 * room(plucks.x + pads.x * 0.5 + more.x * 0.5 + drums.x * 0.12)
    # As loud as it may be, without a click, and quiet at the end.
    x = np.tanh(x / np.abs(x).max() * 1.3)
    fade = np.clip((LAST * BEAT - np.arange(long)) / (4 * BEAT), 0, 1) ** 1.3
    x = x * fade[:, None] * 0.89 / np.abs(x).max()
    x = x[:LAST * BEAT]
    with wave.open(out, 'wb') as f:
        f.setnchannels(2)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes((x * 32767).astype('<i2').tobytes())


main(sys.argv[1])
