#!/usr/bin/env python3
"""Generate procedural tileable-ish textures into assets/textures/ (run: python3 tools/gen_textures.py)"""
import random
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "assets" / "textures"
OUT.mkdir(parents=True, exist_ok=True)
S = 256


def noise_img(rng, palette, block=8):
    img = Image.new("RGB", (S, S))
    cells = (S + block - 1) // block
    px = img.load()
    grid = [[rng.choice(palette) for _ in range(cells)] for _ in range(cells)]
    for y in range(S):
        for x in range(S):
            c = grid[y // block][x // block]
            n = rng.randint(-14, 14)
            px[x, y] = tuple(max(0, min(255, v + n)) for v in c)
    return img


def speckle(img, rng, colors, count, rmin=1, rmax=4):
    d = ImageDraw.Draw(img)
    for _ in range(count):
        r = rng.uniform(rmin, rmax)
        x, y = rng.uniform(0, S), rng.uniform(0, S)
        d.ellipse([x - r, y - r, x + r, y + r], fill=rng.choice(colors))
    return img


rng = random.Random(42)

ground = noise_img(rng, [(74, 102, 44), (88, 112, 50), (101, 116, 55), (84, 94, 46), (110, 102, 64)], 10)
speckle(ground, rng, [(60, 88, 38), (120, 110, 70), (52, 76, 34)], 900, 1, 3)
ground.save(OUT / "ground.png")

bark = Image.new("RGB", (S, S), (96, 68, 44))
d = ImageDraw.Draw(bark)
for _ in range(260):
    x = rng.uniform(0, S)
    w = rng.uniform(1, 5)
    col = rng.choice([(74, 50, 30), (116, 84, 54), (84, 58, 36), (64, 44, 26)])
    d.line([(x, rng.uniform(-20, 40)), (x + rng.uniform(-12, 12), rng.uniform(180, S + 20))], fill=col, width=int(w))
bark.save(OUT / "bark.png")

leaves = noise_img(rng, [(48, 92, 36), (58, 108, 42), (40, 80, 32), (66, 118, 48)], 7)
speckle(leaves, rng, [(84, 138, 60), (34, 66, 28), (100, 150, 72)], 1500, 2, 6)
leaves.save(OUT / "leaves.png")

rock = noise_img(rng, [(128, 128, 124), (112, 112, 110), (142, 140, 132), (100, 100, 98)], 9)
d = ImageDraw.Draw(rock)
for _ in range(60):
    x, y = rng.uniform(0, S), rng.uniform(0, S)
    pts = [(x + rng.uniform(-30, 30), y + rng.uniform(-30, 30)) for _ in range(4)]
    d.line(pts, fill=(78, 78, 76), width=1)
rock.save(OUT / "rock.png")

wood = Image.new("RGB", (S, S), (140, 102, 62))
d = ImageDraw.Draw(wood)
for row in range(4):
    y0 = row * 64
    tone = rng.randint(-16, 16)
    d.rectangle([0, y0, S, y0 + 64], fill=(140 + tone, 102 + tone, 62 + tone))
    d.line([(0, y0), (S, y0)], fill=(84, 58, 32), width=3)
    for _ in range(26):
        y = rng.uniform(y0 + 6, y0 + 58)
        d.line([(0, y), (S, y + rng.uniform(-6, 6))], fill=(118, 84, 48), width=1)
wood.save(OUT / "wood.png")

print("wrote", sorted(p.name for p in OUT.glob("*.png")))
