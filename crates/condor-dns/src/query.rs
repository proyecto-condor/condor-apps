use std::fmt;

use crate::{DnsError, Name};

pub(crate) const HEADER_LEN: usize = 12;
const QUESTION_TAIL_LEN: usize = 4;

/// A standard query with exactly one question. Records after it, such as EDNS, are ignored.
#[derive(Clone, Copy)]
pub struct Query<'a> {
    pub(crate) id: [u8; 2],
    pub(crate) recursion_desired: bool,
    /// Name, type and class as received, echoed back in the answer.
    pub(crate) question: &'a [u8],
    name: Name,
    qtype: u16,
    pub(crate) qclass: u16,
}

impl<'a> Query<'a> {
    pub fn parse(packet: &'a [u8]) -> Result<Self, DnsError> {
        let (header, body) = packet
            .split_first_chunk::<HEADER_LEN>()
            .ok_or(DnsError::Truncated)?;
        let [id0, id1, flags, _, qd0, qd1, ..] = *header;
        let is_response = flags & 0x80 != 0;
        let opcode = (flags >> 3) & 0x0F;
        if is_response || opcode != 0 || u16::from_be_bytes([qd0, qd1]) != 1 {
            return Err(DnsError::Unsupported);
        }

        let (name, name_len) = Name::read(body)?;
        let question = body
            .get(..name_len + QUESTION_TAIL_LEN)
            .ok_or(DnsError::Truncated)?;
        let [.., t0, t1, c0, c1] = *question else {
            return Err(DnsError::Truncated);
        };

        Ok(Self {
            id: [id0, id1],
            recursion_desired: flags & 0x01 != 0,
            question,
            name,
            qtype: u16::from_be_bytes([t0, t1]),
            qclass: u16::from_be_bytes([c0, c1]),
        })
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    pub fn qtype(&self) -> u16 {
        self.qtype
    }
}

impl fmt::Debug for Query<'_> {
    // `question` holds the queried name's bytes, which are the user's browsing.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Query")
            .field("qtype", &self.qtype)
            .field("qclass", &self.qclass)
            .finish_non_exhaustive()
    }
}
