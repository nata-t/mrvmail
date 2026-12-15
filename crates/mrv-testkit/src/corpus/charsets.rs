use encoding_rs::{Encoding, ISO_8859_2, KOI8_R, SHIFT_JIS, WINDOWS_1252};

/// A legacy charset and text written in it, for the non-UTF-8 tenth of the corpus.
#[derive(Debug, Clone, Copy)]
pub struct Charset {
    /// The `charset=` label, as mail programs write it.
    pub label: &'static str,
    pub encoding: &'static Encoding,
    pub text: &'static str,
}

// ANCHOR: charsets
/// The charsets old mail most often uses, each with text it can encode.
pub const CHARSETS: [Charset; 4] = [
    Charset {
        label: "windows-1252",
        encoding: WINDOWS_1252,
        text: "Réunion prévue à l'hôtel, café et crème brûlée compris.",
    },
    Charset {
        label: "iso-8859-2",
        encoding: ISO_8859_2,
        text: "Příští týden se sejdeme v Brně, přineste prosím zprávu.",
    },
    Charset {
        label: "koi8-r",
        encoding: KOI8_R,
        text: "Встреча перенесена на пятницу, отчёт пришлю вечером.",
    },
    Charset {
        label: "shift_jis",
        encoding: SHIFT_JIS,
        text: "来週の会議の資料を添付します。よろしくお願いします。",
    },
];
// ANCHOR_END: charsets

/// `text` in `charset`'s bytes. Every sample above encodes without loss.
#[must_use]
pub fn encode(charset: &Charset) -> Vec<u8> {
    charset.encoding.encode(charset.text).0.into_owned()
}
