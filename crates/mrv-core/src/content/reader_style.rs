use super::Theme;

/// The reader's colors, copied from the design tokens
/// (`apps/desktop/src/shared/design-system/tokens/semantic.*.css`): the
/// frame can't read the app's CSS variables across origins.
struct Palette {
    /// `--surface-base`
    background: &'static str,
    /// `--text-primary`
    text: &'static str,
    /// `--text-muted`
    muted: &'static str,
    /// `--accent`
    link: &'static str,
    /// `--divider`
    rule: &'static str,
    /// `--surface-sunken`, `--surface-hover`, `--border-subtle`, `--border-strong`
    sunken: &'static str,
    hover: &'static str,
    border: &'static str,
    strong: &'static str,
    scheme: &'static str,
}

const LIGHT: Palette = Palette {
    background: "#ffffff",
    text: "#22201c",
    muted: "#706f6c",
    link: "#2383e2",
    rule: "#f5f5f4",
    sunken: "#f6f6f4",
    hover: "#f6f6f6",
    border: "rgb(0 0 0 / 0.08)",
    strong: "rgb(0 0 0 / 0.1)",
    scheme: "light",
};

const DARK: Palette = Palette {
    background: "#191919",
    text: "#e6e6e6",
    muted: "#8d8d8d",
    link: "#2383e2",
    rule: "#212121",
    sunken: "#202020",
    hover: "#313131",
    border: "#313131",
    strong: "#5f5f5f",
    scheme: "dark",
};

// ANCHOR: reader_style
/// The stylesheet every body gets, under the message's own CSS. Type
/// follows the document body of Page 1/Page 2 (Inter 16 / 1.5); quotes
/// get Page 1's 3px bar, 9px from the text; the signature is muted.
#[must_use]
pub fn reader_style(theme: Theme) -> String {
    let p = if theme == Theme::Dark { &DARK } else { &LIGHT };
    format!(
        ":root {{ color-scheme: {scheme}; }}\n\
         html, body {{ margin: 0; padding: 0; background: {bg}; color: {text}; }}\n\
         body {{ font: 16px/1.5 Inter, ui-sans-serif, system-ui, sans-serif; overflow-wrap: anywhere; overflow: hidden; }}\n\
         a {{ color: {link}; }}\n\
         img, video {{ max-width: 100%; height: auto; }}\n\
         hr {{ border: 0; border-top: 1px solid {rule}; }}\n\
         blockquote[type=cite] {{ margin: 0 0 0 0; padding-left: 9px; border-left: 3px solid {text}; color: {muted}; }}\n\
         .mrv-plain {{ white-space: pre-wrap; }}\n\
         .mrv-sig {{ color: {muted}; }}\n{quotes}",
        scheme = p.scheme,
        bg = p.background,
        text = p.text,
        muted = p.muted,
        link = p.link,
        rule = p.rule,
        quotes = quote_style(p),
    )
}
// ANCHOR_END: reader_style

// ANCHOR: quote_style
/// The quote stubs (5.9): a sunken row like Page 2's comment entries
/// (initials, name, date, first words) with an outlined count pill like the
/// remote-content banner's, and a drawn chevron (the frame can't load the
/// app's icons). A folded quote and its "wrote:" line are hidden.
fn quote_style(p: &Palette) -> String {
    format!(
        ".mrv-folded, .mrv-folded-attribution {{ display: none !important; }}\n\
         .mrv-quote-stub {{ display: flex; align-items: center; gap: 8px; width: 100%; box-sizing: border-box; margin: 16px 0; padding: 8px 12px; border: 1px solid {border}; border-radius: 6px; background: {sunken}; color: {muted}; font-family: inherit; font-size: 14px; line-height: 1.4; text-align: left; cursor: pointer; }}\n\
         .mrv-quote-stub:hover {{ background: {hover}; }}\n\
         .mrv-quote-stub:focus-visible {{ outline: 2px solid {link}; outline-offset: 2px; }}\n\
         .mrv-quote-stub[aria-expanded=true] {{ margin-bottom: 8px; }}\n\
         .mrv-quote-avatar {{ flex: none; display: grid; place-items: center; width: 20px; height: 20px; border-radius: 50%; background: {hover}; color: {text}; font-size: 10px; font-weight: 600; }}\n\
         .mrv-quote-who {{ flex: none; max-width: 30%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: {text}; font-weight: 500; }}\n\
         .mrv-quote-when {{ flex: none; white-space: nowrap; }}\n\
         .mrv-quote-text {{ flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}\n\
         .mrv-quote-more {{ flex: none; padding: 0 8px; border: 1px solid {strong}; border-radius: 999px; font-size: 12px; white-space: nowrap; }}\n\
         .mrv-quote-chevron {{ flex: none; width: 6px; height: 6px; margin: 0 4px 3px; border-right: 1.5px solid currentColor; border-bottom: 1.5px solid currentColor; transform: rotate(45deg); }}\n\
         .mrv-quote-stub[aria-expanded=true] .mrv-quote-chevron {{ margin: 3px 4px 0; transform: rotate(-135deg); }}\n\
         blockquote.mrv-quote {{ margin: 0; padding-left: 9px; border-left: 3px solid {rule}; }}\n",
        border = p.border,
        sunken = p.sunken,
        hover = p.hover,
        muted = p.muted,
        link = p.link,
        text = p.text,
        strong = p.strong,
        rule = p.rule,
    )
}
// ANCHOR_END: quote_style
