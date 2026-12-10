//! Data tables compiled in deflated (`build.rs`), inflated once on first use. The web build
//! must stay under GitHub Pages' 100 MB per file, and the JSON tables are a third of it
//! uncompressed.

/// Inflates a table that `build.rs` packed.
pub fn inflate_text(packed: &[u8]) -> String {
    let bytes = miniz_oxide::inflate::decompress_to_vec(packed).expect("a packed table inflates");
    String::from_utf8(bytes).expect("a packed table is UTF-8")
}

/// The text of `data/<table>` (one of `build.rs`'s `PACKED`), inflated on first use and kept.
macro_rules! packed_text {
    ($table:literal) => {{
        static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        TEXT.get_or_init(|| {
            $crate::packed::inflate_text(include_bytes!(concat!(
                env!("OUT_DIR"),
                "/",
                $table,
                ".deflate"
            )))
        })
        .as_str()
    }};
}
pub(crate) use packed_text;

#[cfg(test)]
mod tests {
    #[test]
    fn a_packed_table_reads_as_its_source() {
        assert_eq!(
            packed_text!("culture/chronology.json"),
            include_str!("../../../data/culture/chronology.json")
        );
    }

    #[test]
    fn a_packed_table_is_inflated_once() {
        let first: *const str = packed_text_of_regions();
        assert!(std::ptr::eq(first, packed_text_of_regions()));
    }

    fn packed_text_of_regions() -> &'static str {
        packed_text!("culture/regions.json")
    }
}
