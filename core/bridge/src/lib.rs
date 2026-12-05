// SPDX-License-Identifier: AGPL-3.0-only

//! Versioned local process protocol for the development UI.

use std::io::{self, Read, Write};

use corvus_chat::MAX_INPUT_BYTES;
use serde_json::json;

#[cfg(unix)]
pub mod catalog_protocol;
pub mod cloud;
pub mod credentials;
pub mod history;
#[cfg(feature = "native")]
pub mod model_probe;

pub const PROTOCOL_VERSION: u32 = 1;

pub enum Event<'a> {
    Delta(&'a str),
    Done,
    Limit,
    Error,
}

pub fn read_prompt(input: impl Read) -> io::Result<String> {
    let mut prompt = String::new();
    input
        .take((MAX_INPUT_BYTES + 1) as u64)
        .read_to_string(&mut prompt)?;
    if prompt.len() > MAX_INPUT_BYTES || prompt.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid prompt",
        ));
    }
    Ok(prompt)
}

pub fn write_event(output: &mut impl Write, event: Event<'_>) -> io::Result<()> {
    let value = match event {
        Event::Delta(text) => json!({"v": PROTOCOL_VERSION, "type": "delta", "text": text}),
        Event::Done => json!({"v": PROTOCOL_VERSION, "type": "done"}),
        Event::Limit => json!({"v": PROTOCOL_VERSION, "type": "limit"}),
        Event::Error => json!({"v": PROTOCOL_VERSION, "type": "error"}),
    };
    serde_json::to_writer(&mut *output, &value).map_err(io::Error::other)?;
    output.write_all(b"\n")?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_is_bounded_and_utf8() {
        assert_eq!(read_prompt("Bonjour 🐦".as_bytes()).unwrap(), "Bonjour 🐦");
        assert!(read_prompt(&[0xFF][..]).is_err());
        assert!(read_prompt("  ".as_bytes()).is_err());
        let oversized = vec![b'a'; MAX_INPUT_BYTES + 1];
        assert!(read_prompt(oversized.as_slice()).is_err());
    }

    #[test]
    fn protocol_escapes_text_and_flushes_one_record() {
        let mut bytes = Vec::new();
        write_event(&mut bytes, Event::Delta("a\n世界")).unwrap();
        write_event(&mut bytes, Event::Done).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let records: Vec<serde_json::Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["v"], 1);
        assert_eq!(records[0]["text"], "a\n世界");
        assert_eq!(records[1]["type"], "done");
    }
}
