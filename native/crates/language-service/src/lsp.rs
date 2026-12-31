//! Incremental JSON-RPC message framing for Language Server Protocol transports.
//! JSON parsing and process/socket ownership are intentionally handled by adapters.

/// Errors raised while decoding an LSP Content-Length frame.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FrameError {
    HeaderTooLarge,
    InvalidHeader,
    MissingContentLength,
    InvalidContentLength,
    MessageTooLarge { declared: usize, maximum: usize },
}

/// Incremental LSP frame decoder. Feed arbitrary transport chunks and receive complete bodies.
#[derive(Clone, Debug)]
pub struct LspFramer {
    buffer: Vec<u8>,
    maximum_message_bytes: usize,
    maximum_header_bytes: usize,
}

impl Default for LspFramer {
    fn default() -> Self {
        Self::new(16 * 1024 * 1024)
    }
}

impl LspFramer {
    /// Creates a decoder with a maximum JSON body size.
    pub fn new(maximum_message_bytes: usize) -> Self {
        Self {
            buffer: Vec::new(),
            maximum_message_bytes,
            maximum_header_bytes: 8 * 1024,
        }
    }

    /// Appends a transport chunk and returns every complete JSON body now available.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Vec<u8>>, FrameError> {
        self.buffer.extend_from_slice(chunk);
        let mut messages = Vec::new();

        loop {
            let Some(header_end) = self.buffer.windows(4).position(|window| window == b"\r\n\r\n") else {
                if self.buffer.len() > self.maximum_header_bytes {
                    self.buffer.clear();
                    return Err(FrameError::HeaderTooLarge);
                }
                break;
            };
            if header_end > self.maximum_header_bytes {
                self.buffer.clear();
                return Err(FrameError::HeaderTooLarge);
            }

            let content_length = match parse_content_length(&self.buffer[..header_end]) {
                Ok(length) => length,
                Err(error) => {
                    self.buffer.clear();
                    return Err(error);
                }
            };
            if content_length > self.maximum_message_bytes {
                self.buffer.clear();
                return Err(FrameError::MessageTooLarge {
                    declared: content_length,
                    maximum: self.maximum_message_bytes,
                });
            }

            let body_start = header_end + 4;
            let frame_end = body_start + content_length;
            if self.buffer.len() < frame_end {
                break;
            }

            messages.push(self.buffer[body_start..frame_end].to_vec());
            self.buffer.drain(..frame_end);
        }

        Ok(messages)
    }

    /// Number of bytes currently buffered for an incomplete frame.
    pub fn buffered_bytes(&self) -> usize {
        self.buffer.len()
    }

    /// Discards a partial frame, for example after a transport reconnect.
    pub fn reset(&mut self) {
        self.buffer.clear();
    }
}

fn parse_content_length(header: &[u8]) -> Result<usize, FrameError> {
    let header = std::str::from_utf8(header).map_err(|_| FrameError::InvalidHeader)?;
    let mut content_length = None;
    for line in header.split("\r\n") {
        let Some((name, value)) = line.split_once(':') else {
            return Err(FrameError::InvalidHeader);
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return Err(FrameError::InvalidHeader);
            }
            content_length = Some(
                value.trim().parse::<usize>().map_err(|_| FrameError::InvalidContentLength)?,
            );
        }
    }
    content_length.ok_or(FrameError::MissingContentLength)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_a_frame_split_across_transport_chunks() {
        let mut decoder = LspFramer::default();
        assert!(decoder.push(b"Content-Length: 7\r\n\r\n{").unwrap().is_empty());
        assert_eq!(decoder.buffered_bytes(), 22);
        assert_eq!(decoder.push(b" \"x\" }").unwrap(), vec![b"{ \"x\" }".to_vec()]);
        assert_eq!(decoder.buffered_bytes(), 0);
    }

    #[test]
    fn decodes_multiple_frames_from_one_chunk() {
        let mut decoder = LspFramer::default();
        let input = b"Content-Length: 2\r\n\r\n{}Content-Length: 4\r\n\r\nnull";
        assert_eq!(decoder.push(input).unwrap(), vec![b"{}".to_vec(), b"null".to_vec()]);
    }

    #[test]
    fn accepts_case_insensitive_headers_and_extra_fields() {
        let mut decoder = LspFramer::default();
        let input = b"Content-Type: application/vscode-jsonrpc; charset=utf-8\r\ncontent-length: 2\r\n\r\n{}";
        assert_eq!(decoder.push(input).unwrap(), vec![b"{}".to_vec()]);
    }

    #[test]
    fn rejects_missing_invalid_and_oversized_lengths() {
        let mut decoder = LspFramer::new(4);
        assert_eq!(decoder.push(b"X-Test: yes\r\n\r\n{}"), Err(FrameError::MissingContentLength));
        assert_eq!(decoder.push(b"Content-Length: nope\r\n\r\n"), Err(FrameError::InvalidContentLength));
        assert_eq!(
            decoder.push(b"Content-Length: 5\r\n\r\n"),
            Err(FrameError::MessageTooLarge { declared: 5, maximum: 4 })
        );
    }
}
