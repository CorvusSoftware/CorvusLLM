// SPDX-License-Identifier: AGPL-3.0-only

/// At most one unfinished UTF-8 code point is retained between native pieces.
#[derive(Default)]
pub(crate) struct Utf8Buffer {
    pending: Vec<u8>,
}

impl Utf8Buffer {
    pub(crate) fn push<E>(
        &mut self,
        bytes: &[u8],
        mut emit: impl FnMut(&str) -> Result<(), E>,
    ) -> Result<(), Utf8Error<E>> {
        self.pending.extend_from_slice(bytes);
        match std::str::from_utf8(&self.pending) {
            Ok(text) => {
                if !text.is_empty() {
                    emit(text).map_err(Utf8Error::Sink)?;
                }
                self.pending.clear();
            }
            Err(error) if error.error_len().is_none() => {
                let length = error.valid_up_to();
                let text = std::str::from_utf8(&self.pending[..length])
                    .map_err(|_| Utf8Error::Invalid)?;
                if !text.is_empty() {
                    emit(text).map_err(Utf8Error::Sink)?;
                }
                self.pending.drain(..length);
            }
            Err(_) => return Err(Utf8Error::Invalid),
        }
        Ok(())
    }

    pub(crate) fn is_complete(&self) -> bool {
        self.pending.is_empty()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Utf8Error<E> {
    Invalid,
    Sink(E),
}

#[cfg(test)]
mod tests {
    use super::{Utf8Buffer, Utf8Error};

    #[test]
    fn reassembles_every_byte_boundary() {
        let expected = "Bonjour 世界 🐦";
        let mut buffer = Utf8Buffer::default();
        let mut output = String::new();
        for byte in expected.as_bytes() {
            buffer
                .push(&[*byte], |text| {
                    output.push_str(text);
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
        assert!(buffer.is_complete());
        assert_eq!(output, expected);
    }

    #[test]
    fn incomplete_and_invalid_sequences_are_distinct() {
        let mut buffer = Utf8Buffer::default();
        buffer.push(&[0xF0], |_| Ok::<_, ()>(())).unwrap();
        assert!(!buffer.is_complete());
        assert_eq!(
            buffer.push(&[0xFF], |_| Ok::<_, ()>(())),
            Err(Utf8Error::Invalid)
        );
    }

    #[test]
    fn sink_error_is_preserved() {
        let mut buffer = Utf8Buffer::default();
        assert_eq!(
            buffer.push(b"text", |_| Err(42)),
            Err(Utf8Error::Sink(42))
        );
    }
}
