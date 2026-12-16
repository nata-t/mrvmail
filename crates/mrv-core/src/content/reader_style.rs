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
    scheme: &'static str,
}

const LIGHT: Palette = Palette {
    background: "#ffffff",
    text: "#22201c",
    muted: "#706f6c",
    link: "#2383e2",
    rule: "#f5f5f4",
    scheme: "light",
};

const DARK: Palette = Palette {
    background: "#191919",
    text: "#e6e6e6",
    muted: "#8d8d8d",
    link: "#2383e2",
    rule: "#212121",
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
         .mrv-sig {{ color: {muted}; }}\n",
        scheme = p.scheme,
        bg = p.background,
        text = p.text,
        muted = p.muted,
        link = p.link,
        rule = p.rule,
    )
}
// ANCHOR_END: reader_style
