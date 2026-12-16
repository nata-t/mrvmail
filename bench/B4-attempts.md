# B4 attempts: scrolling the message list

Budget: 60 fps, no frame over 32 ms (13-performance-budgets). Measured with
`just e2e-desktop`: the real Tauri window (WebKitGTK) scrolls `?perf=list`,
200,000 synthetic rows, 120 px a frame for 10 s. The latest numbers are in
`baseline.json`. Every attempt, in order:

| # | Change | Where | Result |
|---|---|---|---|
| 0 | First virtual list: rows re-render every frame, ~7 `Intl.DateTimeFormat` built per row | headless Chromium | 11.5 fps, worst ≈ 1 s |
| 1 | Cache date formatters (`shared/format`): 210 builds cost 19.5 ms, reuse 0.5 ms | headless Chromium | 56–57 fps, worst 33 ms, 14–21 slow |
| 2 | Memoize rows, so a frame draws only the rows coming into view | headless Chromium | 60 fps, worst 16.8 ms, 0 slow |
| 3 | Same code, first run in WebKitGTK, React development build | WebKitGTK | 56.8 fps, worst 38 ms, 6 slow |
| 4 | React production build (`vite build --mode perf`) | WebKitGTK | 57.3–58.5 fps, worst 38–44 ms, 2 slow |
| 5 | Fallback 1, smaller DOM: one translated container instead of a transform per row (rows already fixed height, `contain: strict`, no per-row popovers) | WebKitGTK | 58.8–58.9 fps, worst 34–37 ms, 1–2 slow |
| 6 | 3 s warm-up scroll before measuring, to test a JIT warm-up theory | WebKitGTK | no better (57–58.6 fps): not warm-up |
| 7 | Three runs, median counts (a single run varied from 49 to 59 fps on a busy desktop) | WebKitGTK | median 58.7 fps, worst 46 ms, 2 slow; runs 58.4–59.3 |
| 8 | Same code, Chrome and Telegram closed, after a fresh build (load ≈ 7 at the start) | WebKitGTK | median 54.3 fps; runs 50.9–54.6 |
| 9 | Same, once the load average had settled below 1.5. The laptop was on battery, "balanced" power profile, CPU idling at 400 MHz | WebKitGTK | median 56 fps, worst 32 ms, 0 slow; runs 53.7–58.1 |
| 10 | Same code, on mains power, "performance" profile, load ≈ 0.3 | WebKitGTK | **meets B4**: 60 fps in all three runs, worst 19–23 ms, 0 slow |
| 11 | Real list, 100k imported corpus, battery, "performance" | WebKitGTK | meets B4: 60 fps, worst 29 ms |
| 12 | Same, battery, "balanced" (2026-12-15) | WebKitGTK | median 53.9 fps, a 104 ms frame in the first run: misses B4b |
| 13 | Same, battery, "balanced", with the frame trace (2026-12-16), twice | WebKitGTK | meets B4b: medians 57.3 and 57.7 fps, worst 40 and 52 ms; slow frames match neither row mounts nor page arrivals |

With nothing moving the window holds 60 fps (worst gap 18 ms), so the target
is reachable. Slow frames fall mid-run, 1–4 per 10 s, while other apps are
running (load average ≈ 2–3).

**Result:** the code meets B4 on mains power. The misses came from the
laptop's power state: on battery with the "balanced" profile, frames wait for
a CPU idling at 400 MHz to wake, and the median drops to about 56 fps. Whether
B4 must also hold on battery is settled at 4.8.6, on imported mail. Fallbacks
2 (canvas rows) and 3 (another renderer) were not needed.

From attempt 10 on, `baseline.json` records the power state with each run.
