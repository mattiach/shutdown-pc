# Preview

Promotional images of Shutdown Timer, rebuilt from screenshots whenever the interface changes noticeably.

- `screenshots/`: captures of the app window, taken by hand at 150% display scale.
- `src/`: `00-overview.html`, styled by `preview.css`: the whole flow (set the time, countdown, PC off). The
  same page gives both layouts: wide (three steps side by side) and square (the two windows overlapping).
- `renders/wide/` (1920×1080) and `renders/square/` (1200×1200): the generated PNGs. Never edit them by hand.

## Updating

1. Save new screenshots over the files in `screenshots/`:

   | File        | Screen                                  |
   | ----------- | --------------------------------------- |
   | `app.png`   | Idle, 30m preset selected               |
   | `app-3.png` | Countdown running                       |

2. From the repository root, run:

   ```powershell
   powershell -ExecutionPolicy Bypass -File preview\render.ps1
   ```

   It uses headless Microsoft Edge; set `EDGE_PATH` if it is not in the default location.

3. Check the PNGs in `renders/`.

The screenshots are shown at their captured size, so they stay sharp; a capture at a different scale changes
how much of the page it fills. Texts and icons (inline SVG) are in the page; texts must match the app
(`src/main.rs`).
