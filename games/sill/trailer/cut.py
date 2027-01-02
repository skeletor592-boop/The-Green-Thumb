#!/usr/bin/env python3
"""Puts the trailer of The Green Thumb together: the shots that the game took of itself, words and music.

    python3 games/sill/trailer/cut.py folder-of-pictures music.wav font.ttf out.mp4
"""
import glob
import re
import subprocess
import sys
from multiprocessing import Pool
from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageEnhance

RATE = 30
# The film is this large, however large the pictures are: words are sharp in any case.
SIZE = (1920, 1080)
BEAT = 15
CREAM, LEAF = (252, 244, 226), (178, 214, 112)
# In the order they are shown, with how many beats each is long. (The same as in `games/sill/src/trailer.rs`.)
SHOTS = [('dawn', 8), ('seed', 8), ('burst_room', 6), ('burst_sun', 4), ('burst_yard', 6), ('soil', 3), ('water', 5), ('hose', 8), ('sprinklers', 4), ('friends', 8), ('bugs', 4), ('sell', 4), ('parcel', 4), ('lights', 4), ('bag', 4), ('day', 8), ('house', 8), ('parade', 8), ('wide', 4), ('end', 14)]
# What is said: from which beat to which, how large, and how high in the picture.
WORDS = [
    (2, 7.4, 'A QUIET CABIN', 1.0, 0.80), (9.5, 14.8, 'ONE SEED', 1.0, 0.82),
    (16, 21.6, 'GROW', 2.2, 0.80), (22, 25.6, 'EVERYTHING', 1.8, 0.80), (26, 31.6, '51 KINDS OF PLANTS', 1.35, 0.82),
    (32, 34.7, 'FILL', 1.35, 0.82), (35, 39.6, 'WATER', 1.35, 0.82), (41, 47.6, 'GRAB THE HOSE', 1.35, 0.82), (48, 51.6, 'OR GO AUTOMATIC', 1.35, 0.82),
    (52.5, 59.6, 'CO-OP FOR UP TO FOUR', 1.35, 0.84), (60, 63.6, 'FIGHT PESTS', 1.35, 0.84), (64, 67.6, 'SELL', 1.6, 0.86), (68, 71.6, 'ORDER', 1.6, 0.84), (72, 75.6, 'BUILD', 1.6, 0.84), (76, 79.6, 'LEARN', 1.6, 0.86),
    (81.5, 87.5, 'MAKE A LITTLE MONEY', 1.0, 0.84), (89, 95.5, 'UNLOCK A WHOLE HOUSE', 1.2, 0.84), (104, 107.6, 'MAKE IT YOURS', 1.35, 0.82),
]
END = 108
FLASHES = [16, 96, 108]


def words(size, text, points, font, colour, middle):
    """Letters with a soft shadow, about a place, on nothing."""
    out = Image.new('RGBA', size, (0, 0, 0, 0))
    face = ImageFont.truetype(font, points)
    stroke = max(1, points // 26)
    shadow = Image.new('L', size, 0)
    ImageDraw.Draw(shadow).text((middle[0], middle[1] + points * 0.05), text, 255, face, 'mm', stroke_width=stroke * 3)
    shadow = shadow.filter(ImageFilter.GaussianBlur(points * 0.13))
    out.paste((8, 14, 6, 255), mask=shadow)
    ImageDraw.Draw(out).text(middle, text, colour, face, 'mm', stroke_width=stroke, stroke_fill=colour)
    return out


def ease(k):
    k = min(max(k, 0.0), 1.0)
    return 1 - (1 - k) ** 3


def frame(job):
    path, number, font = job
    picture = Image.open(path).convert('RGB')
    if picture.size != SIZE:
        picture = picture.resize(SIZE, Image.LANCZOS).filter(ImageFilter.UnsharpMask(2, 40, 2))
    (w, h), beat = picture.size, number / BEAT
    # A little more colour than a room has by itself.
    picture = ImageEnhance.Color(picture).enhance(1.08)
    said = []
    for start, stop, text, large, high in WORDS:
        if start <= beat < stop:
            said.append((text, large * h * 0.078, high, CREAM, beat - start, stop - beat))
    if beat >= END + 1:
        said.append(('THE GREEN THUMB', h * 0.165, 0.40, CREAM, beat - END - 1, 99))
    if beat >= END + 4:
        said.append(('YOUR HOUSE. YOUR GARDEN. YOUR FRIENDS.', h * 0.042, 0.555, LEAF, beat - END - 4, 99))
    if beat >= END + 6:
        said.append(('WINDOWS & LINUX', h * 0.036, 0.64, CREAM, beat - END - 6, 99))
    if beat >= END:
        dark = Image.new('RGB', (w, h), (6, 14, 8))
        picture = Image.blend(picture, dark, 0.38 * ease((beat - END) / 2))
    for text, points, high, colour, since, left in said:
        there = ease(since / 0.34)
        seen = min(there, ease(left / 0.3))
        # (Whole pixels would make it jump.)
        points = max(8, int(points * (1.0 + 0.28 * (1 - there) + 0.006 * min(since, 8))))
        layer = words((w, h), text, points, font, colour, (w / 2, h * high))
        if seen < 1:
            layer.putalpha(layer.getchannel('A').point(lambda a: int(a * seen)))
        picture.paste(layer, mask=layer.getchannel('A'))
    for at in FLASHES:
        if 0 <= beat - at < 0.6:
            picture = Image.blend(picture, Image.new('RGB', (w, h), (255, 250, 235)), 0.7 * (1 - (beat - at) / 0.6) ** 2)
    whole = sum(b for _, b in SHOTS)
    shown = min(ease(beat / 2), (whole - beat) / 2.5, 1.0)
    if shown < 1:
        picture = Image.blend(Image.new('RGB', (w, h)), picture, max(shown, 0))
    return picture.tobytes()


def main(folder, music, font, out):
    jobs, missing = [], []
    for name, beats in SHOTS:
        found = {int(re.search(r'_(\d+)\.\w+$', p)[1]): p for p in glob.glob(f'{folder}/{name}_[0-9]*')}
        for i in range(beats * BEAT):
            if i not in found:
                missing.append(f'{name}_{i:04}')
            jobs.append((found.get(i), len(jobs), font))
    if missing:
        sys.exit(f'{len(missing)} pictures are missing: {missing[:5]}')
    w, h = SIZE
    film = ['ffmpeg', '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-r', str(RATE), '-i', '-', '-i', music,
            '-af', 'loudnorm=I=-14:TP=-1.2:LRA=9', '-ar', '48000', '-c:v', 'libx264', '-preset', 'medium', '-crf', '23', '-maxrate', '10M', '-bufsize', '20M', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '224k', '-movflags', '+faststart', '-shortest', out]
    # (The helpers first: started later, they would hold ffmpeg's input open, and it would never end.)
    with Pool(4) as pool, subprocess.Popen(film, stdin=subprocess.PIPE) as p:
        for picture in pool.imap(frame, jobs, 4):
            p.stdin.write(picture)
        p.stdin.close()
        sys.exit(p.wait())


if __name__ == '__main__':
    main(*sys.argv[1:])
