//! The JSON of the candidates contract, written by hand: four fields do not justify a
//! serialization crate. The server rejects unknown fields, so nothing else is written.

use std::fmt::Write;

use condor_engine::{Candidate, CandidateSource};

const SECONDS_PER_DAY: u64 = 86_400;

pub(super) fn encode(source: CandidateSource, batch: &[Candidate]) -> String {
    let source = match source {
        CandidateSource::Browsing => "browsing",
        CandidateSource::Sms => "sms",
    };
    let mut json = format!(r#"{{"source":"{source}","items":["#);
    for (index, candidate) in batch.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push_str(r#"{"domain":"#);
        push_string(&mut json, candidate.domain.as_str());
        if let Some(url) = &candidate.url {
            json.push_str(r#","url":"#);
            push_string(&mut json, url);
        }
        let _ = write!(json, r#","hour":"{}"}}"#, iso_hour(candidate.hour));
    }
    json.push_str("]}");
    json
}

/// `data.accepted` of a success envelope.
pub(super) fn accepted(text: &str) -> Option<u32> {
    let after = text.split(r#""accepted":"#).nth(1)?;
    let digits: String = after
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

fn push_string(json: &mut String, value: &str) {
    json.push('"');
    for c in value.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(json, "\\u{:04x}", u32::from(c));
            }
            c => json.push(c),
        }
    }
    json.push('"');
}

/// `2026-12-13T14:00:00Z` for the Unix hour `hour` (UTC).
fn iso_hour(hour: u64) -> String {
    let days = hour / SECONDS_PER_DAY;
    let hour_of_day = hour % SECONDS_PER_DAY / 3_600;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour_of_day:02}:00:00Z")
}

/// Howard Hinnant's `civil_from_days`, for days since 1970-01-01.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use condor_engine::Domain;

    use super::*;

    #[test]
    fn writes_utc_hours() {
        assert_eq!(iso_hour(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_hour(1_797_170_400), "2026-12-13T14:00:00Z");
        assert_eq!(iso_hour(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_hour(1_798_758_000), "2026-12-31T23:00:00Z");
    }

    #[test]
    fn writes_the_url_only_when_there_is_one_and_escapes_it() {
        let candidate = Candidate::new(
            Domain::parse("pagos-banco.test").unwrap(),
            Some(String::from(r#"https://pagos-banco.test/a"b\c"#)),
            1_797_171_900,
        );
        assert_eq!(
            encode(CandidateSource::Sms, &[candidate]),
            r#"{"source":"sms","items":[{"domain":"pagos-banco.test","url":"https://pagos-banco.test/a\"b\\c","hour":"2026-12-13T14:00:00Z"}]}"#
        );
    }

    #[test]
    fn reads_the_accepted_count() {
        assert_eq!(
            accepted(r#"{"ok":true,"data":{"accepted": 12},"error":null,"meta":{}}"#),
            Some(12)
        );
        assert_eq!(accepted(r#"{"ok":true}"#), None);
    }
}
