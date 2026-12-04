// SPDX-License-Identifier: AGPL-3.0-only

use std::io::BufRead;
use std::time::Instant;

use corvus_chat::Generation;

use crate::ProviderError;

const MAX_FRAME_BYTES: usize = 64 * 1024;
const MAX_WIRE_BYTES: usize = 4 * 1024 * 1024;

pub(crate) fn check(generation: &Generation, deadline: Instant) -> Result<(), ProviderError> {
    if generation.is_stop_requested() {
        return Err(ProviderError::Cancelled);
    }
    if Instant::now() >= deadline {
        return Err(ProviderError::Deadline);
    }
    Ok(())
}

pub(crate) struct SseReader<R> {
    reader: R,
    received: usize,
}

impl<R: BufRead> SseReader<R> {
    pub(crate) fn new(reader: R) -> Self {
        Self {
            reader,
            received: 0,
        }
    }

    pub(crate) fn next(
        &mut self,
        generation: &Generation,
        deadline: Instant,
    ) -> Result<String, ProviderError> {
        let mut data = String::new();
        loop {
            let bytes = self.line(generation, deadline)?;
            let line = std::str::from_utf8(&bytes).map_err(|_| ProviderError::InvalidResponse)?;
            let line = line.trim_end_matches('\n').trim_end_matches('\r');
            if line.is_empty() {
                if !data.is_empty() {
                    data.pop();
                    return Ok(data);
                }
            } else if let Some(value) = line.strip_prefix("data:") {
                let value = value.strip_prefix(' ').unwrap_or(value);
                if value.len() >= MAX_FRAME_BYTES - data.len() {
                    return Err(ProviderError::OutputLimit);
                }
                data.push_str(value);
                data.push('\n');
            }
        }
    }

    fn line(
        &mut self,
        generation: &Generation,
        deadline: Instant,
    ) -> Result<Vec<u8>, ProviderError> {
        let mut line = Vec::new();
        loop {
            check(generation, deadline)?;
            let buffer = self
                .reader
                .fill_buf()
                .map_err(|_| ProviderError::Transport)?;
            if buffer.is_empty() {
                return Err(ProviderError::InvalidResponse);
            }
            let count = buffer
                .iter()
                .position(|byte| *byte == b'\n')
                .map_or(buffer.len(), |index| index + 1);
            if count > MAX_FRAME_BYTES - line.len() || count > MAX_WIRE_BYTES - self.received {
                return Err(ProviderError::OutputLimit);
            }
            line.extend_from_slice(&buffer[..count]);
            self.reader.consume(count);
            self.received += count;
            if line.last() == Some(&b'\n') {
                return Ok(line);
            }
        }
    }
}
