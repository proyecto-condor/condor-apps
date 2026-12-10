use crate::DomainError;

const MAX_DOMAIN_LEN: usize = 253;
const MAX_LABEL_LEN: usize = 63;

/// A normalized domain: lowercase ASCII (punycode), no trailing dot.
/// It can only be built through [`Domain::parse`], so it is always valid.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Domain(String);

impl Domain {
    pub fn parse(input: &str) -> Result<Self, DomainError> {
        // The root dot is stripped after IDNA mapping, which turns `。` and other full stops into `.`.
        let mut ascii = idna::domain_to_ascii(input).map_err(|_| DomainError::InvalidDomain)?;
        if ascii.ends_with('.') {
            ascii.pop();
        }
        if !is_valid_ascii_domain(&ascii) {
            return Err(DomainError::InvalidDomain);
        }
        Ok(Self(ascii))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The domain and each parent, most specific first, without the bare TLD:
    /// `a.b.falso.com` → `a.b.falso.com`, `b.falso.com`, `falso.com`.
    /// A single-label domain yields only itself.
    pub fn self_and_parents(&self) -> impl Iterator<Item = &str> {
        let name = self.0.as_str();
        let parents = name
            .match_indices('.')
            .map(move |(dot, _)| &name[dot + 1..])
            .filter(|parent| parent.contains('.'));
        std::iter::once(name).chain(parents)
    }
}

fn is_valid_ascii_domain(name: &str) -> bool {
    !name.is_empty() && name.len() <= MAX_DOMAIN_LEN && name.split('.').all(is_valid_label)
}

// Underscores are allowed because real DNS queries carry them (`_dmarc`, SRV records).
fn is_valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= MAX_LABEL_LEN
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(input: &str) -> String {
        match Domain::parse(input) {
            Ok(domain) => domain.0,
            Err(error) => format!("error: {error}"),
        }
    }

    #[test]
    fn lowercases() {
        assert_eq!(parsed("Pagos-Acueducto.COM"), "pagos-acueducto.com");
    }

    #[test]
    fn removes_trailing_dot() {
        assert_eq!(parsed("falso.com."), "falso.com");
        assert_eq!(parsed("falso\u{3002}com\u{3002}"), "falso.com");
    }

    #[test]
    fn converts_unicode_to_punycode() {
        assert_eq!(parsed("bancoañejo.com"), "xn--bancoaejo-q6a.com");
        assert_eq!(parsed("BANCOAÑEJO.com"), "xn--bancoaejo-q6a.com");
    }

    #[test]
    fn keeps_underscore_labels() {
        assert_eq!(parsed("_dmarc.falso.com"), "_dmarc.falso.com");
    }

    #[test]
    fn rejects_invalid_input() {
        for input in [
            "",
            ".",
            "falso..com",
            ".falso.com",
            "falso.com..",
            "fal so.com",
            "-falso.com",
            "falso-.com",
            "falso.com/login",
            "https://falso.com",
            "user@falso.com",
            &format!("{}.com", "a".repeat(64)),
            &format!("{}aaa.co", "a.".repeat(124)),
        ] {
            assert_eq!(
                Domain::parse(input),
                Err(DomainError::InvalidDomain),
                "{input:?}"
            );
        }
    }

    #[test]
    fn accepts_max_lengths() {
        let label = "a".repeat(63);
        assert!(Domain::parse(&format!("{label}.com")).is_ok());
        let name = format!("{}aa.co", "a.".repeat(124));
        assert_eq!(name.len(), 253);
        assert!(Domain::parse(&name).is_ok());
    }

    #[test]
    fn yields_self_and_parents_without_tld() {
        let domain = Domain(String::from("a.b.falso.com"));
        let chain: Vec<&str> = domain.self_and_parents().collect();
        assert_eq!(chain, ["a.b.falso.com", "b.falso.com", "falso.com"]);
    }

    #[test]
    fn single_label_yields_itself() {
        let domain = Domain(String::from("localhost"));
        let chain: Vec<&str> = domain.self_and_parents().collect();
        assert_eq!(chain, ["localhost"]);
    }
}
