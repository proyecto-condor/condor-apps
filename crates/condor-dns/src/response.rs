use std::net::IpAddr;

use crate::query::HEADER_LEN;
use crate::{DnsError, Query};

const TYPE_A: u16 = 1;
const TYPE_AAAA: u16 = 28;
const CLASS_IN: u16 = 1;
const NOERROR: u8 = 0;
const NXDOMAIN: u8 = 3;
/// Points at the question's name, which always starts right after the header.
const QUESTION_NAME_POINTER: [u8; 2] = [0xC0, HEADER_LEN as u8];

impl Query<'_> {
    /// Writes "this name does not exist" into `out` and returns the answer's length.
    pub fn write_nxdomain(&self, out: &mut [u8]) -> Result<usize, DnsError> {
        let mut writer = Writer { out, len: 0 };
        self.write_head(&mut writer, NXDOMAIN, 0)?;
        Ok(writer.len)
    }

    /// Writes an answer that sends the name to `address` and returns its length.
    ///
    /// A query for any other record type gets an empty answer, so a client asking for
    /// AAAA or HTTPS records cannot reach the real host past an IPv4 block page.
    pub fn write_address(
        &self,
        address: IpAddr,
        ttl_seconds: u32,
        out: &mut [u8],
    ) -> Result<usize, DnsError> {
        match address {
            IpAddr::V4(ip) => self.write_record(TYPE_A, &ip.octets(), ttl_seconds, out),
            IpAddr::V6(ip) => self.write_record(TYPE_AAAA, &ip.octets(), ttl_seconds, out),
        }
    }

    /// Answers with one record, or with none when the query asks for something else.
    fn write_record(
        &self,
        record_type: u16,
        data: &[u8],
        ttl_seconds: u32,
        out: &mut [u8],
    ) -> Result<usize, DnsError> {
        let answers = self.qtype() == record_type && self.qclass == CLASS_IN;

        let mut writer = Writer { out, len: 0 };
        self.write_head(&mut writer, NOERROR, u16::from(answers))?;
        if answers {
            writer.put(&QUESTION_NAME_POINTER)?;
            writer.put(&record_type.to_be_bytes())?;
            writer.put(&CLASS_IN.to_be_bytes())?;
            writer.put(&ttl_seconds.to_be_bytes())?;
            // An IP address is 4 or 16 bytes.
            writer.put(&(data.len() as u16).to_be_bytes())?;
            writer.put(data)?;
        }
        Ok(writer.len)
    }

    fn write_head(
        &self,
        writer: &mut Writer<'_>,
        rcode: u8,
        answer_count: u16,
    ) -> Result<(), DnsError> {
        const RESPONSE: u8 = 0x80;
        const RECURSION_AVAILABLE: u8 = 0x80;
        writer.put(&self.id)?;
        writer.put(&[
            RESPONSE | u8::from(self.recursion_desired),
            RECURSION_AVAILABLE | rcode,
        ])?;
        writer.put(&1u16.to_be_bytes())?;
        writer.put(&answer_count.to_be_bytes())?;
        writer.put(&[0; 4])?;
        writer.put(self.question)
    }
}

struct Writer<'a> {
    out: &'a mut [u8],
    len: usize,
}

impl Writer<'_> {
    fn put(&mut self, bytes: &[u8]) -> Result<(), DnsError> {
        let end = self.len + bytes.len();
        self.out
            .get_mut(self.len..end)
            .ok_or(DnsError::BufferTooSmall)?
            .copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }
}
