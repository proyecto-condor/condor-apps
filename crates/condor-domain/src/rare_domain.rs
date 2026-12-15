use crate::{Domain, DomainHash, PopularDomains, SeenDomains};

/// Names that only mean something inside a home or a company network, and reverse lookups.
/// `condor-backend` rejects these too.
const LOCAL_SUFFIXES: [&str; 11] = [
    "local",
    "localhost",
    "lan",
    "home",
    "internal",
    "intranet",
    "corp",
    "private",
    "localdomain",
    "home.arpa",
    "arpa",
];

/// The registrable domain to send for review when the person visited `visited` and it was not
/// blocked, or `None`: it is popular, already sent, or a local name (ADR 0010).
pub fn rare_domain(
    visited: &Domain,
    popular: &PopularDomains,
    seen: &SeenDomains,
) -> Option<Domain> {
    if is_local(visited) {
        return None;
    }
    let registrable = visited.registrable()?;
    let hash = DomainHash::from(&registrable);
    (!popular.contains(hash) && !seen.contains(hash)).then_some(registrable)
}

fn is_local(domain: &Domain) -> bool {
    let name = domain.as_str();
    domain.labels() == 1
        || domain.is_ip_literal()
        || LOCAL_SUFFIXES.iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|rest| rest.ends_with('.'))
        })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn domain(name: &str) -> Domain {
        Domain::parse(name).unwrap()
    }

    fn popular() -> PopularDomains {
        PopularDomains::new(&[domain("google.com"), domain("github.io")])
    }

    fn rare(name: &str, seen: &SeenDomains) -> Option<String> {
        rare_domain(&domain(name), &popular(), seen).map(|d| d.as_str().to_owned())
    }

    #[test]
    fn sends_the_registrable_domain_of_a_rare_name() {
        let seen = SeenDomains::new(8);
        assert_eq!(
            rare("cdn.tienda-nueva.test", &seen).as_deref(),
            Some("tienda-nueva.test")
        );
        assert_eq!(
            rare("pagos.banco-nuevo.com.co", &seen).as_deref(),
            Some("banco-nuevo.com.co")
        );
    }

    #[test]
    fn sends_the_subdomain_on_a_shared_platform() {
        let seen = SeenDomains::new(8);
        assert_eq!(
            rare("www.estafa.vercel.app", &seen).as_deref(),
            Some("estafa.vercel.app")
        );
    }

    #[test]
    fn keeps_popular_domains_on_the_phone() {
        let seen = SeenDomains::new(8);
        assert_eq!(rare("mail.google.com", &seen), None);
    }

    #[test]
    fn sends_each_domain_once() {
        let seen = SeenDomains::from_hashes(8, [DomainHash::from(&domain("tienda-nueva.test"))]);
        assert_eq!(rare("www.tienda-nueva.test", &seen), None);
    }

    #[test]
    fn keeps_local_names_ip_literals_and_reverse_lookups_on_the_phone() {
        let seen = SeenDomains::new(8);
        for name in [
            "impresora",
            "router.local",
            "nas.home.arpa",
            "pc.lan",
            "intranet.empresa.internal",
            "192.168.1.1",
            "1.0.168.192.in-addr.arpa",
            "localhost",
            "fileserver.corp",
            "nas.private",
            "com",
        ] {
            assert_eq!(rare(name, &seen), None, "{name}");
        }
    }
}
