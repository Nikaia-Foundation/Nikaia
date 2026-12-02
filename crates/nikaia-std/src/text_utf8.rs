// crates/nikaia-std/src/text_utf8.rs
//
// `text::from_utf8`, a platform primitive (ADR-platform-layer-v1): one call to
// `Text::from_utf8`, which takes the list over, and its error mapped to the
// `NotText` that `Bytes::text` gives for the same bytes.

/// `bytes` as text, checked once and taken over: the vector's memory becomes
/// the text and nothing is copied (ADR-373 D5). `NotText` at the earliest
/// byte that is not UTF-8, as `b.text()` throws it.
pub fn from_utf8(bytes: crate::block::List<u8>) -> Result<crate::block::Text, crate::io::IoError> {
    crate::block::Text::from_utf8(bytes).map_err(|at| {
        crate::io::IoError::NotText(format!(
            "bytes that are not UTF-8 from byte {}",
            at.valid_up_to()
        ))
    })
}
