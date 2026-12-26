# Tecloid Landing Page — 5×3 Popups Video

Source assets and rebuild script for the 7.5s 16:9 dark-theme looping demo video (`feature-popups.mp4`, `feature-popups.webm`, `feature-popups-poster.webp`).

## Contents

- `build_video.py` — renders all UI assets from Tecloid's dark-theme tokens (`apps/slint-shell/ui/theme.slint`) and real `Left Hand Control` data (`crates/tecloid-core/assets/lhc1.tecloid-keymap`), composites 60 fps frames, and encodes MP4 + WebM + poster WebP via `ffmpeg`.
- `assets/` — saved standalone PNG assets:
  - `bg-glass.png` — 1280×720 glassy vector abstract dark background
  - `emoji-popup.png`, `emoji-popup-press.png` — 5×3 Emoji (`Chat` 2/2) popup
  - `system-popup.png`, `system-popup-press.png` — 5×3 Quick Actions (`System` 2/2) popup
  - `msg-before.png`, `msg-after.png` — floating message pill before/after emoji insertion
  - `osd-muted.png` — system OSD confirmation pill
- `out/` — final deliverables for the landing page:
  - `feature-popups.mp4` (H.264, `yuv420p`, `+faststart`)
  - `feature-popups.webm` (VP9)
  - `feature-popups-poster.webp`

## Rebuild

From the repository root:

```sh
python3 dev-files/landing-popups-video/build_video.py
```

## HTML snippet

```html
<video autoplay muted loop playsinline poster="/feature-popups-poster.webp">
  <source src="/feature-popups.webm" type="video/webm" />
  <source src="/feature-popups.mp4" type="video/mp4" />
</video>
```
