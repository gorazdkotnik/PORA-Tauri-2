const MAX_INPUT_BYTES: usize = 16 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct TextStats {
    pub(crate) bytes: usize,
    pub(crate) scalar_values: usize,
    pub(crate) lines: usize,
}

pub(crate) fn inspect(text: &str) -> Result<TextStats, &'static str> {
    let bytes = text.len();
    if bytes > MAX_INPUT_BYTES {
        return Err("Vnos presega 16 KiB v UTF-8.");
    }

    Ok(TextStats {
        bytes,
        scalar_values: text.chars().count(),
        lines: text.lines().count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_utf8_bytes_from_unicode_scalar_values() {
        assert_eq!(
            inspect("A🙂č\nRust"),
            Ok(TextStats {
                bytes: 12,
                scalar_values: 8,
                lines: 2,
            })
        );
    }

    #[test]
    fn handles_empty_text_and_crlf() {
        assert_eq!(
            inspect(""),
            Ok(TextStats {
                bytes: 0,
                scalar_values: 0,
                lines: 0,
            })
        );
        assert_eq!(inspect("a\r\nb\r\n").unwrap().lines, 2);
    }

    #[test]
    fn enforces_the_limit_in_utf8_bytes() {
        let boundary = "🙂".repeat(MAX_INPUT_BYTES / "🙂".len());
        assert_eq!(inspect(&boundary).unwrap().bytes, MAX_INPUT_BYTES);
        assert!(inspect(&(boundary + "a")).is_err());
    }
}
