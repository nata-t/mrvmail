# Design

| Surface | Built from | Notes |
|---|---|---|
| `message-header` | `message-header__reader-open__light__01` (Notion Mail's reader); Page 2's comment header for the avatar (U6) | Subject and labels over a divider, sender name over "To …", date right; exact time in a tooltip |
| Details popover | Page 2's property rows (U6) | Every header field; Copy per address; "Show all headers" switch |
| Message body | Page 1's document body (U5) via `reader_style.rs` | Inter 16 / 1.5, 3 px quote bar, muted signature; the frame can't load the app's Inter yet (`missing-reference`) |
| `loading-state`, `error-state` | Skeleton lines; `ErrorState` with the U2 sync-error drawing | No captures (`missing-reference`) |
