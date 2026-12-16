Seed inputs for the `sanitize_html` fuzz target that Phase 27.3 adds. Each
file is one hostile HTML body; the target asserts the output contains no
script, event handler, frame, form or uncounted remote URL.
