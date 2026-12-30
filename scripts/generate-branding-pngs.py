#!/usr/bin/env python3
"""Render ConureOS v0.1 'Plume' vector assets to lightweight PNGs for Plymouth & branding."""

from pathlib import Path
import cairo
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
BRANDING_DIR = REPO_ROOT / "branding"
PLYMOUTH_DIR = REPO_ROOT / "archiso/airootfs/usr/share/plymouth/themes/conure-plume"

OBS = (0x0B / 255.0, 0x0E / 255.0, 0x14 / 255.0)
HAIR = (0x1F / 255.0, 0x27 / 255.0, 0x35 / 255.0)
SUN = (0xF5 / 255.0, 0xC4 / 255.0, 0x00 / 255.0)
TEXT = (0xE6 / 255.0, 0xED / 255.0, 0xF3 / 255.0)

HEAD_BODY = [
    (178, 44), (204, 54), (234, 62), (242, 82), (230, 116), (220, 94),
    (204, 86), (196, 90), (210, 100), (194, 114), (178, 134), (158, 156),
    (124, 182), (84, 206), (22, 238), (58, 196), (32, 204), (76, 168),
    (108, 144), (132, 118), (146, 92), (140, 72), (120, 62), (142, 54),
    (128, 38), (156, 44), (148, 26), (176, 42),
]
EYE_CUTOUT = [(186, 60), (202, 65), (192, 75), (176, 70)]
BODY_SLASH = [(164, 108), (142, 134), (104, 164), (122, 140), (148, 114)]
WING_UPPER = [(134, 94), (108, 80), (48, 56), (86, 92), (116, 112)]
WING_MID = [(118, 122), (84, 108), (26, 96), (66, 124), (98, 138)]
WING_LOWER = [(96, 146), (68, 136), (28, 136), (58, 154), (80, 160)]


def trace_poly(ctx: cairo.Context, pts: list[tuple[float, float]]) -> None:
    ctx.move_to(*pts[0])
    for x, y in pts[1:]:
        ctx.line_to(x, y)
    ctx.close_path()


def draw_emblem(ctx: cairo.Context, size: int) -> None:
    scale = size / 256.0
    ctx.save()
    ctx.scale(scale, scale)
    ctx.set_fill_rule(cairo.FILL_RULE_EVEN_ODD)
    ctx.set_source_rgb(*SUN)

    trace_poly(ctx, HEAD_BODY)
    trace_poly(ctx, EYE_CUTOUT)
    trace_poly(ctx, BODY_SLASH)
    ctx.fill()

    trace_poly(ctx, WING_UPPER)
    ctx.fill()

    trace_poly(ctx, WING_MID)
    ctx.fill()

    trace_poly(ctx, WING_LOWER)
    ctx.fill()
    ctx.restore()


def save_optimized_png(surface: cairo.ImageSurface, dest: Path, transparent: bool = True) -> None:
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_suffix(".raw.png")
    surface.write_to_png(str(tmp))
    img = Image.open(tmp)
    if transparent:
        img = img.convert("RGBA").quantize(colors=64, method=Image.Quantize.FASTOCTREE)
    else:
        img = img.convert("RGB").quantize(colors=64, method=Image.Quantize.MEDIANCUT)
    img.save(dest, optimize=True)
    tmp.unlink()


def render_emblem_png(size: int, dest: Path) -> None:
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, size, size)
    ctx = cairo.Context(surf)
    ctx.set_antialias(cairo.ANTIALIAS_BEST)
    draw_emblem(ctx, size)
    save_optimized_png(surf, dest, transparent=True)


def render_wordmark_png(width: int, height: int, dest: Path, with_emblem: bool = True) -> None:
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, width, height)
    ctx = cairo.Context(surf)
    ctx.set_antialias(cairo.ANTIALIAS_BEST)
    if not with_emblem:
        # Transparent monospace wordmark for Plymouth (emblem is drawn separately & pulsed)
        ctx.select_font_face("DejaVu Sans Mono", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
        ctx.set_font_size(24)
        label_left = "CONURE"
        label_right = "OS"
        tracking = 7.0
        # Compute centered width
        def tracked_width(text: str) -> float:
            total = 0.0
            for idx, ch in enumerate(text):
                ext = ctx.text_extents(ch)
                total += ext.x_advance + (tracking if idx < len(text) - 1 else 0.0)
            return total

        gap = 18.0
        total_w = tracked_width(label_left) + gap + tracked_width(label_right)
        x = (width - total_w) / 2.0
        y = height * 0.68

        ctx.set_source_rgb(*TEXT)
        for ch in label_left:
            ctx.move_to(x, y)
            ctx.show_text(ch)
            x += ctx.text_extents(ch).x_advance + tracking
        x += gap - tracking

        ctx.set_source_rgb(*SUN)
        for ch in label_right:
            ctx.move_to(x, y)
            ctx.show_text(ch)
            x += ctx.text_extents(ch).x_advance + tracking
        save_optimized_png(surf, dest, transparent=True)
        return

    # Opaque banner wordmark for branding/
    ctx.set_source_rgb(*OBS)
    ctx.rectangle(0, 0, width, height)
    ctx.fill()

    ctx.save()
    ctx.translate(18, 8)
    draw_emblem(ctx, 80)
    ctx.restore()

    ctx.select_font_face("DejaVu Sans Mono", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
    ctx.set_font_size(36)
    x = 120.0
    y = 58.0
    tracking = 8.0
    ctx.set_source_rgb(*TEXT)
    for ch in "CONURE":
        ctx.move_to(x, y)
        ctx.show_text(ch)
        x += ctx.text_extents(ch).x_advance + tracking
    x += 12.0
    ctx.set_source_rgb(*SUN)
    for ch in "OS":
        ctx.move_to(x, y)
        ctx.show_text(ch)
        x += ctx.text_extents(ch).x_advance + tracking

    ctx.set_source_rgb(*HAIR)
    ctx.rectangle(120, 72, 380, 2)
    ctx.fill()
    ctx.set_source_rgb(*SUN)
    ctx.rectangle(120, 72, 118, 2)
    ctx.fill()
    save_optimized_png(surf, dest, transparent=False)


def render_bar_png(width: int, height: int, rgb: tuple[float, float, float], dest: Path) -> None:
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, width, height)
    ctx = cairo.Context(surf)
    ctx.set_source_rgb(*rgb)
    ctx.rectangle(0, 0, width, height)
    ctx.fill()
    save_optimized_png(surf, dest, transparent=False)


def main() -> None:
    render_emblem_png(256, BRANDING_DIR / "conure-emblem-256.png")
    render_emblem_png(128, BRANDING_DIR / "conure-emblem-128.png")
    render_wordmark_png(560, 96, BRANDING_DIR / "conure-wordmark.png", with_emblem=True)

    # Lightweight Plymouth theme assets
    render_emblem_png(160, PLYMOUTH_DIR / "emblem.png")
    render_wordmark_png(360, 44, PLYMOUTH_DIR / "wordmark.png", with_emblem=False)
    render_bar_png(280, 2, HAIR, PLYMOUTH_DIR / "progress-bg.png")
    render_bar_png(280, 2, SUN, PLYMOUTH_DIR / "progress-bar.png")

    total = sum(p.stat().st_size for p in list(BRANDING_DIR.glob("*.svg")) + list(BRANDING_DIR.glob("*.png")) + list(PLYMOUTH_DIR.glob("*.png")))
    print(f"Generated ConureOS branding & Plymouth assets. Total size: {total} bytes ({total/1024:.1f} KiB)")
    for p in sorted(list(BRANDING_DIR.iterdir()) + list(PLYMOUTH_DIR.glob("*.png"))):
        print(f"  {p.relative_to(REPO_ROOT)}: {p.stat().st_size} bytes")


if __name__ == "__main__":
    main()
