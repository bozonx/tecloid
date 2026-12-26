#!/usr/bin/env python3
"""
Builds the 7.5s 16:9 dark-theme looping demo video for the Tecloid landing page
("5x3 On-screen Menus" / Emoji + Left Hand Control System Quick Actions).

All intermediate UI assets are saved to ./assets/ and the final deliverables
(MP4, WebM, poster WebP) are written to ./out/.

Usage:
    python3 dev-files/landing-popups-video/build_video.py
"""

from __future__ import annotations

import json
import math
import subprocess
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parent.parent
ASSETS_DIR = ROOT / "assets"
OUT_DIR = ROOT / "out"

WIDTH = 1280
HEIGHT = 800
FPS = 60
DURATION = 7.5
TOTAL_FRAMES = int(FPS * DURATION)

# Exact Tecloid dark-theme tokens from apps/slint-shell/ui/theme.slint
C_SURFACE = (20, 20, 22, 255)      # #141416
C_CARD = (28, 28, 31, 255)         # #1c1c1f
C_TEXT = (244, 244, 245, 255)      # #f4f4f5
C_MUTED = (161, 161, 170, 255)     # #a1a1aa
C_ACCENT = (77, 204, 255, 255)     # #4dccff
C_SELECTED = (22, 50, 70, 255)     # #163246
C_DIVIDER = (46, 46, 51, 255)      # #2e2e33

FONT_REGULAR = "/usr/share/fonts/noto/NotoSans-Regular.ttf"
FONT_MEDIUM = "/usr/share/fonts/noto/NotoSans-Medium.ttf"
FONT_BOLD = "/usr/share/fonts/noto/NotoSans-Bold.ttf"
FONT_EMOJI = str(REPO / "apps/slint-shell/ui/fonts/TecloidEmoji.ttf")

HOTKEYS = ["Q", "W", "E", "R", "T", "A", "S", "D", "F", "G", "Z", "X", "C", "V", "B"]
KEY_CODES = [f"Key{k}" for k in HOTKEYS]


def load_lhc_pages() -> tuple[list[str], list[str]]:
    lhc_path = REPO / "crates/tecloid-core/assets/lhc1.tecloid-keymap"
    with open(lhc_path, "r", encoding="utf-8") as f:
        data = json.load(f)
    emoji_cells = data["emojiMenuPages"][1]["cells"]  # "Chat"
    system_cells = data["quickMenuPages"][1]["cells"]  # "System"
    emojis = [emoji_cells.get(k, "") for k in KEY_CODES]
    systems = [system_cells.get(k, {}).get("name", "") for k in KEY_CODES]
    return emojis, systems


def render_emoji_bitmap(char: str, target_px: int) -> Image.Image:
    """Render CBDT color emoji at native 109px strike and downscale cleanly."""
    canvas = Image.new("RGBA", (140, 140), (0, 0, 0, 0))
    draw = ImageDraw.Draw(canvas)
    efont = ImageFont.truetype(FONT_EMOJI, 109)
    draw.text((70, 70), char, font=efont, anchor="mm", embedded_color=True)
    bbox = canvas.getbbox()
    if bbox:
        canvas = canvas.crop(bbox)
    w, h = canvas.size
    scale = target_px / max(w, h, 1)
    nw, nh = max(1, int(round(w * scale))), max(1, int(round(h * scale)))
    return canvas.resize((nw, nh), Image.Resampling.LANCZOS)


def wrap_text(draw: ImageDraw.ImageDraw, text: str, font: ImageFont.FreeTypeFont, max_w: int) -> list[str]:
    words = text.split(" ")
    lines: list[str] = []
    cur = ""
    for w in words:
        cand = f"{cur} {w}".strip()
        if draw.textlength(cand, font=font) <= max_w or not cur:
            cur = cand
        else:
            lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines[:3]


def add_drop_shadow(img: Image.Image, pad: int = 36, offset_y: int = 14, radius: int = 22, alpha: int = 155) -> Image.Image:
    w, h = img.size
    out = Image.new("RGBA", (w + pad * 2, h + pad * 2), (0, 0, 0, 0))
    shadow = Image.new("RGBA", (w + pad * 2, h + pad * 2), (0, 0, 0, 0))
    # Use alpha channel of img as shadow mask
    mask = img.split()[3].point(lambda p: int(p * (alpha / 255.0)))
    black = Image.new("RGBA", (w, h), (0, 0, 0, 255))
    black.putalpha(mask)
    shadow.paste(black, (pad, pad + offset_y), black)
    shadow = shadow.filter(ImageFilter.GaussianBlur(radius))
    out.alpha_composite(shadow)
    out.alpha_composite(img, (pad, pad))
    return out


def render_popup(
    width: int,
    height: int,
    page_name: str,
    page_label: str,
    items: list[str],
    is_emoji: bool,
    highlight_index: int | None = None,
    scale: int = 2,
) -> Image.Image:
    """Render an authentic dark-theme Tecloid PopupGridBody at 2x supersampling."""
    W, H = width * scale, height * scale
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Outer popup surface
    r_popup = 16 * scale
    draw.rounded_rectangle(
        (0, 0, W - 1, H - 1),
        radius=r_popup,
        fill=C_SURFACE,
        outline=C_DIVIDER,
        width=scale,
    )

    ui_scale = width / (480.0 if is_emoji else 780.0)
    s = scale * ui_scale
    pad = int(round(16 * s))
    header_h = int(round(32 * s))
    font_title = ImageFont.truetype(FONT_BOLD, max(12, int(round(16 * s))))
    font_muted = ImageFont.truetype(FONT_REGULAR, max(10, int(round(12 * s))))
    font_close = ImageFont.truetype(FONT_REGULAR, max(12, int(round(18 * s))))
    font_hotkey = ImageFont.truetype(FONT_BOLD, max(10, int(round(12 * s))))
    font_cell = ImageFont.truetype(FONT_MEDIUM, max(11, int(round(13 * s))))

    # Header
    draw.text((pad, pad + header_h // 2), page_name, font=font_title, fill=C_TEXT, anchor="lm")
    close_x = W - pad - int(round(14 * s))
    draw.text((close_x, pad + header_h // 2 - scale), "×", font=font_close, fill=C_MUTED, anchor="mm")
    draw.text((close_x - int(round(24 * s)), pad + header_h // 2), page_label, font=font_muted, fill=C_MUTED, anchor="rm")

    # 3x5 Grid
    grid_top = pad + header_h + int(round(12 * s))
    gap_x = int(round(8 * s))
    gap_y = int(round(12 * s))
    cell_w = (W - 2 * pad - 4 * gap_x) // 5
    cell_h = (H - grid_top - pad - 2 * gap_y) // 3
    r_cell = int(round(10 * s))

    for row in range(3):
        for col in range(5):
            idx = row * 5 + col
            cx = pad + col * (cell_w + gap_x)
            cy = grid_top + row * (cell_h + gap_y)
            is_hl = highlight_index == idx

            fill = C_SELECTED if is_hl else C_CARD
            outline = C_ACCENT if is_hl else C_DIVIDER
            outline_w = max(2, int(round(2 * s))) if is_hl else max(1, int(round(s)))

            draw.rounded_rectangle(
                (cx, cy, cx + cell_w, cy + cell_h),
                radius=r_cell,
                fill=fill,
                outline=outline,
                width=outline_w,
            )

            # Hotkey label top-left
            draw.text(
                (cx + int(round(8 * s)), cy + int(round(5 * s))),
                HOTKEYS[idx],
                font=font_hotkey,
                fill=C_ACCENT,
                anchor="lt",
            )

            content = items[idx]
            if is_emoji and content:
                em = render_emoji_bitmap(content, int(round(30 * s)))
                ex = cx + (cell_w - em.width) // 2
                ey = cy + int(round(18 * s)) + (cell_h - int(round(22 * s)) - em.height) // 2
                img.alpha_composite(em, (ex, ey))
            elif content:
                lines = wrap_text(draw, content, font_cell, cell_w - int(round(16 * s)))
                line_h = int(round(16.5 * s))
                total_h = len(lines) * line_h
                ty = cy + int(round(18 * s)) + (cell_h - int(round(22 * s)) - total_h) // 2 + line_h // 2
                for line in lines:
                    draw.text(
                        (cx + cell_w // 2, ty),
                        line,
                        font=font_cell,
                        fill=C_TEXT,
                        anchor="mm",
                    )
                    ty += line_h

    # Downscale 2x -> 1x with LANCZOS for razor-sharp antialiasing
    return img.resize((width, height), Image.Resampling.LANCZOS)


def render_keycap_pill(label: str, pressed: bool = False) -> Image.Image:
    """Render a sleek dark keycap HUD badge."""
    scale = 2
    font = ImageFont.truetype(FONT_BOLD, 16 * scale)
    tmp = Image.new("RGBA", (10, 10))
    d = ImageDraw.Draw(tmp)
    tw = int(d.textlength(label, font=font))
    pad_x = 18 * scale
    w = max(48 * scale, tw + pad_x * 2)
    h = 42 * scale

    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    fill = (22, 50, 70, 245) if pressed else (24, 24, 28, 235)
    outline = C_ACCENT if pressed else (72, 74, 84, 255)
    draw.rounded_rectangle(
        (scale, scale, w - scale - 1, h - scale - 1),
        radius=10 * scale,
        fill=fill,
        outline=outline,
        width=2 * scale if pressed else scale,
    )
    draw.text((w // 2, h // 2), label, font=font, fill=C_ACCENT if pressed else C_TEXT, anchor="mm")
    out = img.resize((w // scale, h // scale), Image.Resampling.LANCZOS)
    return add_drop_shadow(out, pad=14, offset_y=5, radius=10, alpha=120)


def render_message_pill(with_emoji: bool) -> Image.Image:
    """Render a minimal dark chat/editor input pill at top-center."""
    scale = 2
    w, h = 360 * scale, 52 * scale
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle(
        (scale, scale, w - scale - 1, h - scale - 1),
        radius=14 * scale,
        fill=(20, 20, 24, 238),
        outline=(62, 64, 74, 255),
        width=scale,
    )
    font = ImageFont.truetype(FONT_MEDIUM, 16 * scale)
    base_text = "Release shipped! "
    tx = 22 * scale
    ty = h // 2
    draw.text((tx, ty), base_text, font=font, fill=C_TEXT, anchor="lm")
    tw = int(draw.textlength(base_text, font=font))

    if with_emoji:
        em = render_emoji_bitmap("🔥", 24 * scale)
        img.alpha_composite(em, (tx + tw + 2 * scale, (h - em.height) // 2))
        cursor_x = tx + tw + em.width + 10 * scale
    else:
        cursor_x = tx + tw + 4 * scale

    draw.rounded_rectangle(
        (cursor_x, 14 * scale, cursor_x + 2 * scale, h - 14 * scale),
        radius=scale,
        fill=C_ACCENT,
    )
    out = img.resize((w // scale, h // scale), Image.Resampling.LANCZOS)
    return add_drop_shadow(out, pad=18, offset_y=8, radius=14, alpha=130)


def render_osd_muted() -> Image.Image:
    """Render a sleek dark system OSD confirmation pill."""
    scale = 2
    w, h = 250 * scale, 64 * scale
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle(
        (scale, scale, w - scale - 1, h - scale - 1),
        radius=16 * scale,
        fill=(20, 20, 24, 244),
        outline=C_ACCENT,
        width=int(1.5 * scale),
    )
    em = render_emoji_bitmap("🔇", 26 * scale)
    img.alpha_composite(em, (26 * scale, (h - em.height) // 2))
    font = ImageFont.truetype(FONT_BOLD, 17 * scale)
    draw.text((66 * scale, h // 2), "Audio Muted", font=font, fill=C_TEXT, anchor="lm")
    out = img.resize((w // scale, h // scale), Image.Resampling.LANCZOS)
    return add_drop_shadow(out, pad=22, offset_y=10, radius=18, alpha=145)


def ease_out_cubic(x: float) -> float:
    x = max(0.0, min(1.0, x))
    return 1.0 - (1.0 - x) ** 3


def ease_in_out_cubic(x: float) -> float:
    x = max(0.0, min(1.0, x))
    return 4 * x * x * x if x < 0.5 else 1 - ((-2 * x + 2) ** 3) / 2


def composite_centered(
    canvas: Image.Image,
    layer: Image.Image,
    cx: int,
    cy: int,
    opacity: float = 1.0,
    scale: float = 1.0,
) -> None:
    if opacity <= 0.005 or scale <= 0.01:
        return
    im = layer
    if abs(scale - 1.0) > 0.002:
        nw = max(1, int(round(im.width * scale)))
        nh = max(1, int(round(im.height * scale)))
        im = im.resize((nw, nh), Image.Resampling.LANCZOS)
    if opacity < 0.995:
        im = im.copy()
        a = im.split()[3].point(lambda p: int(p * opacity))
        im.putalpha(a)
    x = int(round(cx - im.width / 2))
    y = int(round(cy - im.height / 2))
    canvas.alpha_composite(im, (x, y))


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    bg_path = ASSETS_DIR / "bg-glass.png"
    if not bg_path.exists():
        raise FileNotFoundError(f"Missing background image: {bg_path}")
    bg = Image.open(bg_path).convert("RGBA").resize((WIDTH, HEIGHT), Image.Resampling.LANCZOS)

    emojis, systems = load_lhc_pages()

    # 1. Generate and save all standalone UI assets so they can be inspected/reused
    emoji_idle = add_drop_shadow(
        render_popup(660, 482, "Chat", "2/2", emojis, is_emoji=True, highlight_index=None)
    )
    emoji_press = add_drop_shadow(
        render_popup(660, 482, "Chat", "2/2", emojis, is_emoji=True, highlight_index=0)  # KeyQ = 🔥
    )
    sys_idle = add_drop_shadow(
        render_popup(1040, 475, "System", "2/2", systems, is_emoji=False, highlight_index=None)
    )
    sys_press = add_drop_shadow(
        render_popup(1040, 475, "System", "2/2", systems, is_emoji=False, highlight_index=2)  # KeyE = Mute
    )

    msg_before = render_message_pill(with_emoji=False)
    msg_after = render_message_pill(with_emoji=True)
    osd_muted = render_osd_muted()

    kc_emoji_open = render_keycap_pill("Emoji Menu", pressed=True)
    kc_q = render_keycap_pill("Q", pressed=True)
    kc_sys_open = render_keycap_pill("Quick Actions", pressed=True)
    kc_e = render_keycap_pill("E", pressed=True)

    emoji_idle.save(ASSETS_DIR / "emoji-popup.png")
    emoji_press.save(ASSETS_DIR / "emoji-popup-press.png")
    sys_idle.save(ASSETS_DIR / "system-popup.png")
    sys_press.save(ASSETS_DIR / "system-popup-press.png")
    msg_before.save(ASSETS_DIR / "msg-before.png")
    msg_after.save(ASSETS_DIR / "msg-after.png")
    osd_muted.save(ASSETS_DIR / "osd-muted.png")
    print("Saved standalone UI assets to", ASSETS_DIR)

    # 2. Stream 60fps RGB24 frames directly into ffmpeg -> MP4
    mp4_path = OUT_DIR / "feature-popups.mp4"
    webm_path = OUT_DIR / "feature-popups.webm"
    poster_path = OUT_DIR / "feature-popups-poster.webp"

    ffmpeg_mp4 = [
        "ffmpeg", "-y",
        "-f", "rawvideo", "-pix_fmt", "rgb24",
        "-s", f"{WIDTH}x{HEIGHT}", "-r", str(FPS),
        "-i", "pipe:0",
        "-c:v", "libx264", "-preset", "slow", "-crf", "19",
        "-pix_fmt", "yuv420p", "-movflags", "+faststart",
        str(mp4_path),
    ]
    proc = subprocess.Popen(ffmpeg_mp4, stdin=subprocess.PIPE, stderr=subprocess.DEVNULL)
    assert proc.stdin is not None

    poster_frame_idx = int(1.2 * FPS)  # Crisp frame showing the Emoji 5x3 popup

    for frame in range(TOTAL_FRAMES):
        t = frame / FPS
        canvas = bg.copy()

        # --- Top message pill (0.05s .. 3.10s) ---
        if 0.05 <= t <= 3.15:
            if t < 0.30:
                op = ease_out_cubic((t - 0.05) / 0.25)
            elif t > 2.85:
                op = 1.0 - ease_in_out_cubic((t - 2.85) / 0.30)
            else:
                op = 1.0
            pill = msg_after if t >= 2.10 else msg_before
            sc = 1.0
            if 2.10 <= t <= 2.30:
                p = (t - 2.10) / 0.20
                sc = 1.0 + 0.035 * math.sin(p * math.pi)
            composite_centered(canvas, pill, WIDTH // 2, 72, opacity=op, scale=sc)

        # --- Phase 1: Emoji Popup (0.45s .. 2.30s) ---
        if 0.45 <= t <= 2.30:
            if t < 0.70:
                k = ease_out_cubic((t - 0.45) / 0.25)
                op, sc, dy = k, 0.94 + 0.06 * k, int((1 - k) * 14)
            elif t > 2.05:
                k = ease_in_out_cubic((t - 2.05) / 0.25)
                op, sc, dy = 1.0 - k, 1.0 - 0.04 * k, int(-k * 10)
            else:
                op, sc, dy = 1.0, 1.0, 0
            pop = emoji_press if t >= 1.55 else emoji_idle
            composite_centered(canvas, pop, WIDTH // 2, 400 + dy, opacity=op, scale=sc)

        # --- Phase 2: System Quick Actions Popup (3.45s .. 5.75s) ---
        if 3.45 <= t <= 5.75:
            if t < 3.70:
                k = ease_out_cubic((t - 3.45) / 0.25)
                op, sc, dy = k, 0.94 + 0.06 * k, int((1 - k) * 14)
            elif t > 5.50:
                k = ease_in_out_cubic((t - 5.50) / 0.25)
                op, sc, dy = 1.0 - k, 1.0 - 0.04 * k, int(-k * 10)
            else:
                op, sc, dy = 1.0, 1.0, 0
            pop = sys_press if t >= 5.00 else sys_idle
            composite_centered(canvas, pop, WIDTH // 2, 375 + dy, opacity=op, scale=sc)

        # --- System OSD confirmation ("Audio Muted", 5.65s .. 7.15s) ---
        if 5.65 <= t <= 7.15:
            if t < 5.90:
                k = ease_out_cubic((t - 5.65) / 0.25)
                op, sc, dy = k, 0.92 + 0.08 * k, int((1 - k) * 12)
            elif t > 6.85:
                k = ease_in_out_cubic((t - 6.85) / 0.30)
                op, sc, dy = 1.0 - k, 1.0 - 0.03 * k, 0
            else:
                op, sc, dy = 1.0, 1.0, 0
            composite_centered(canvas, osd_muted, WIDTH // 2, 390 + dy, opacity=op, scale=sc)

        # --- Bottom keycap HUD ---
        def draw_kc(kc_img: Image.Image, t0: float, t1: float) -> None:
            if t0 <= t <= t1:
                if t < t0 + 0.12:
                    op = ease_out_cubic((t - t0) / 0.12)
                elif t > t1 - 0.14:
                    op = 1.0 - ease_in_out_cubic((t - (t1 - 0.14)) / 0.14)
                else:
                    op = 1.0
                composite_centered(canvas, kc_img, WIDTH // 2, 728, opacity=op)

        draw_kc(kc_emoji_open, 0.20, 0.95)
        draw_kc(kc_q, 1.50, 2.25)
        draw_kc(kc_sys_open, 3.20, 3.95)
        draw_kc(kc_e, 4.95, 5.70)

        rgb = canvas.convert("RGB")
        if frame == poster_frame_idx:
            rgb.save(poster_path, "WEBP", quality=92)
        proc.stdin.write(rgb.tobytes())

    proc.stdin.close()
    ret = proc.wait()
    if ret != 0:
        raise RuntimeError(f"ffmpeg MP4 encoding failed with code {ret}")

    # 3. Transcode MP4 -> WebM (VP9) for modern browsers
    subprocess.run(
        [
            "ffmpeg", "-y", "-i", str(mp4_path),
            "-c:v", "libvpx-vp9", "-crf", "30", "-b:v", "0",
            "-row-mt", "1", "-pix_fmt", "yuv420p",
            str(webm_path),
        ],
        check=True,
        stderr=subprocess.DEVNULL,
    )

    print("Done!")
    for p in (mp4_path, webm_path, poster_path):
        print(f"  {p} ({p.stat().st_size / 1024:.1f} KB)")


if __name__ == "__main__":
    main()
