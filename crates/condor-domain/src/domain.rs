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

    /// The registrable domain (eTLD+1) by the whole Public Suffix List, private section
    /// included: `login.banco.com.co` → `banco.com.co`, and on a shared platform the
    /// subdomain, `estafa.vercel.app` → `estafa.vercel.app`. `None` for a bare suffix.
    pub fn registrable(&self) -> Option<Self> {
        psl::domain_str(&self.0).map(|registrable| Self(registrable.to_owned()))
    }

    /// Whether the last label is a suffix the Public Suffix List knows (`com`, `co`, `app`),
    /// not one it only assumes (`test`, a typo).
    pub fn has_known_suffix(&self) -> bool {
        psl::suffix(self.0.as_bytes()).is_some_and(|suffix| suffix.is_known())
    }

    /// Every label is a number: an IPv4 address written as a name.
    pub fn is_ip_literal(&self) -> bool {
        self.0
            .split('.')
            .all(|label| label.bytes().all(|b| b.is_ascii_digit()))
    }

    pub fn labels(&self) -> usize {
        self.0.split('.').count()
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
    fn finds_the_registrable_domain() {
        for (name, registrable) in [
            ("login.pagos.banco.com.co", Some("banco.com.co")),
            ("banco.com", Some("banco.com")),
            ("estafa.vercel.app", Some("estafa.vercel.app")),
            ("a.estafa.vercel.app", Some("estafa.vercel.app")),
            ("cdn.tienda-nueva.test", Some("tienda-nueva.test")),
            ("com.co", None),
            ("vercel.app", None),
        ] {
            let domain = Domain::parse(name).unwrap_or_else(|_| unreachable!("{name}"));
            assert_eq!(
                domain.registrable().as_ref().map(Domain::as_str),
                registrable,
                "{name}"
            );
        }
    }

    #[test]
    fn knows_real_suffixes_only() {
        assert!(Domain(String::from("banco.com.co")).has_known_suffix());
        assert!(!Domain(String::from("banco.test")).has_known_suffix());
    }

    #[test]
    fn spots_ip_literals() {
        assert!(Domain(String::from("192.168.1.10")).is_ip_literal());
        assert!(!Domain(String::from("1.example.com")).is_ip_literal());
    }

    #[test]
    fn single_label_yields_itself() {
        let domain = Domain(String::from("localhost"));
        let chain: Vec<&str> = domain.self_and_parents().collect();
        assert_eq!(chain, ["localhost"]);
    }
}
