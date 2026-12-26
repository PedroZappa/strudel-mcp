//! Shared offset conversions for tree-sitter (bytes) and LSP/formatter (UTF-16).

use strudel_core::SourceLocation;

/// Convert a byte offset from tree-sitter into an LSP-style UTF-16 location.
///
/// Recovery grammars can report offsets inside a multi-byte character, so the
/// offset is clamped to the nearest character boundary before slicing.
pub fn byte_to_location(source: &str, byte_offset: usize) -> SourceLocation {
    let mut boundary = byte_offset.min(source.len());
    while boundary > 0 && !source.is_char_boundary(boundary) {
        boundary -= 1;
    }
    let utf16_offset: usize = source[..boundary].chars().map(char::len_utf16).sum();
    utf16_to_location(source, utf16_offset)
}

/// Convert a UTF-16 code-unit offset into an LSP-style line/character location.
pub fn utf16_to_location(source: &str, utf16_offset: usize) -> SourceLocation {
    let mut utf16_pos = 0usize;
    let mut line = 0u32;
    let mut line_start = 0usize;
    for ch in source.chars() {
        let width = ch.len_utf16();
        if utf16_pos + width > utf16_offset {
            break;
        }
        utf16_pos += width;
        if ch == '\n' {
            line += 1;
            line_start = utf16_pos;
        }
    }
    SourceLocation {
        line,
        utf16_column: utf16_offset.saturating_sub(line_start) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::{byte_to_location, utf16_to_location};

    #[test]
    fn ascii_offsets() {
        let location = byte_to_location("abc\ndef", 5);
        assert_eq!(location.line, 1);
        assert_eq!(location.utf16_column, 1);
    }

    #[test]
    fn non_ascii_utf16_columns() {
        let source = "😀x\ny";
        assert_eq!(utf16_to_location(source, 3).utf16_column, 3);
        let location = utf16_to_location(source, 5);
        assert_eq!(location.line, 1);
        assert_eq!(location.utf16_column, 1);
    }

    #[test]
    fn byte_offset_inside_multibyte_char_is_clamped() {
        let source = "😀x";
        let location = byte_to_location(source, 2);
        assert_eq!(location.line, 0);
        assert_eq!(location.utf16_column, 0);
        assert_eq!(byte_to_location(source, 5).utf16_column, 3);
    }
}
