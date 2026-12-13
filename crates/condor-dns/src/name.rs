use std::fmt;

use crate::DnsError;

const MAX_LABEL_LEN: usize = 63;
// 255 bytes on the wire (RFC 1035 §2.3.4) are 253 characters with dots between labels.
const MAX_TEXT_LEN: usize = 253;

/// The queried name as dotted text, held inline so reading a query costs no allocation.
/// Letter case is the client's; normalizing is the domain rules' job.
#[derive(Clone, Copy)]
pub struct Name {
    text: [u8; MAX_TEXT_LEN],
    len: usize,
}

impl Name {
    /// Reads the labels at the start of `wire` and returns how many bytes they take.
    pub(crate) fn read(wire: &[u8]) -> Result<(Self, usize), DnsError> {
        let mut name = Self {
            text: [0; MAX_TEXT_LEN],
            len: 0,
        };
        let mut read = 0;
        loop {
            let label_len = usize::from(*wire.get(read).ok_or(DnsError::Truncated)?);
            read += 1;
            if label_len == 0 {
                return Ok((name, read));
            }
            // Also rejects compression pointers, which have nothing to point back to in a question.
            if label_len > MAX_LABEL_LEN {
                return Err(DnsError::InvalidName);
            }
            let label = wire
                .get(read..read + label_len)
                .ok_or(DnsError::Truncated)?;
            name.push(label)?;
            read += label_len;
        }
    }

    fn push(&mut self, label: &[u8]) -> Result<(), DnsError> {
        // A dot inside a label would read as a different name once joined.
        if !label.iter().all(|&b| b.is_ascii_graphic() && b != b'.') {
            return Err(DnsError::InvalidName);
        }
        if self.len > 0 {
            self.append(b".")?;
        }
        self.append(label)
    }

    fn append(&mut self, bytes: &[u8]) -> Result<(), DnsError> {
        let end = self.len + bytes.len();
        self.text
            .get_mut(self.len..end)
            .ok_or(DnsError::InvalidName)?
            .copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }

    /// Empty for the root.
    pub fn as_str(&self) -> &str {
        // Only printable ASCII is ever stored, so neither fallback is reachable.
        self.text
            .get(..self.len)
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
            .unwrap_or_default()
    }
}

impl fmt::Debug for Name {
    // Queried names are the user's browsing: they must not reach a log through `{:?}`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Name(..)")
    }
}
