"""Draws Phoenix's logo (docs/phoenix-logo.png) and icon (apps/phoenix/phoenix.ico), and writes its
shapes down for the settings menu (crates/phoenix-gpu/src/host/emblem.rs).

Everything is drawn from curves here: no picture of anything else is used. Needs Pillow.
"""
import math
import pathlib

from PIL import Image, ImageChops, ImageDraw

N = 2048
SHAPES = []  # every polygon drawn, for the menu
ROOT = pathlib.Path(__file__).resolve().parent.parent


def bezier(a, b, c, d, steps=60):
    for i in range(steps + 1):
        t = i / steps
        u = 1 - t
        yield (
            u**3 * a[0] + 3 * u * u * t * b[0] + 3 * u * t * t * c[0] + t**3 * d[0],
            u**3 * a[1] + 3 * u * u * t * b[1] + 3 * u * t * t * c[1] + t**3 * d[1],
        )


def blade(draw, a, b, c, d, wide, both=False):
    """A feather: a curve that is `wide` a third of the way along and a point at its end."""
    line = list(bezier(a, b, c, d))
    left, right = [], []
    for i, (x, y) in enumerate(line):
        p, q = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]
        length = math.hypot(q[0] - p[0], q[1] - p[1]) or 1
        nx, ny = (p[1] - q[1]) / length, (q[0] - p[0]) / length
        t = i / (len(line) - 1)
        half = wide * (0.45 + 0.55 * math.sin(min(t / 0.35, 1) * math.pi / 2)) * (1 - t**2.2) / 2
        left.append((x + nx * half, y + ny * half))
        right.append((x - nx * half, y - ny * half))
    draw.polygon(left + right[::-1], fill=255)
    # (Every tenth point is enough for a small picture.)
    shape = left[::10] + right[::10][::-1]
    SHAPES.append(shape)
    if both:
        SHAPES.append([(N - x, y) for x, y in shape])


def bird():
    half = Image.new("L", (N, N), 0)
    d = ImageDraw.Draw(half)
    # The wing: feathers from the shoulder, the outer ones longer and higher.
    for tip, bend, wide in (
        ((1890, 330), (1500, 1120), 190),
        ((1850, 640), (1500, 1230), 175),
        ((1730, 900), (1430, 1290), 160),
        ((1560, 1110), (1330, 1320), 145),
    ):
        blade(d, (1060, 1090), (1200, 1190), bend, tip, wide, both=True)
    # The tail: flames down and out.
    blade(d, (1030, 1250), (1110, 1450), (1290, 1560), (1330, 1860), 130, both=True)
    wings = ImageChops.lighter(half, half.transpose(Image.Transpose.FLIP_LEFT_RIGHT))
    d = ImageDraw.Draw(wings)
    blade(d, (1024, 1180), (1010, 1480), (1040, 1700), (1024, 1990), 170)
    # The body and the neck, the head turned to the right with its beak, and three crest feathers.
    def body(step):
        return (
            list(bezier((1024, 1420), (800, 1180), (880, 900), (930, 700)))[::step]
            + list(bezier((930, 700), (950, 520), (1060, 440), (1150, 520)))[::step]
            + [(1290, 600), (1140, 640)]
            + list(bezier((1140, 640), (1090, 760), (1250, 1120), (1024, 1420)))[::step]
        )

    d.polygon(body(1), fill=255)
    SHAPES.append(body(6))
    for tip in ((860, 250), (980, 190), (1090, 250)):
        blade(d, (1030, 560), (1000, 470), (tip[0] + 40, tip[1] + 140), tip, 62)
    d.ellipse((1078, 545, 1114, 581), fill=0)
    return wings


def fire():
    """Yellow at the heart, then orange, red and deep crimson outwards."""
    stops = [(0.0, (255, 226, 110)), (0.30, (255, 158, 44)), (0.62, (240, 72, 36)), (1.0, (150, 18, 58))]
    small = Image.new("RGB", (256, 256))
    for y in range(256):
        for x in range(256):
            t = min(math.hypot(x - 128, (y - 150) * 0.95) / 140, 1)
            for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
                if t <= t1:
                    k = (t - t0) / (t1 - t0)
                    small.putpixel((x, y), tuple(round(m + (n - m) * k) for m, n in zip(c0, c1)))
                    break
    return small.resize((N, N), Image.Resampling.BICUBIC)


logo = fire().convert("RGBA")
logo.putalpha(bird())
logo.resize((512, 512), Image.Resampling.LANCZOS).save(ROOT / "docs/phoenix-logo.png", optimize=True)
tight = logo.crop(logo.getbbox())
side = max(tight.size)
square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
square.paste(tight, ((side - tight.width) // 2, (side - tight.height) // 2))
square.resize((256, 256), Image.Resampling.LANCZOS).save(
    ROOT / "apps/phoenix/phoenix.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)]
)

rows = "".join(
    "    &[" + ", ".join(f"({round(x / 8)}, {round(y / 8)})" for x, y in shape) + "],\n" for shape in SHAPES
)
(ROOT / "crates/phoenix-gpu/src/host/emblem.rs").write_text(
    "//! Phoenix's firebird as polygons on a 256x256 field, for the settings menu's title.\n"
    "//! Written by `tools/make_logo.py`; change it there.\n\n"
    "pub(super) const FIREBIRD: &[&[(u8, u8)]] = &[\n" + rows + "];\n",
    newline="\n",
)
