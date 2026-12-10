use crate::{Domain, DomainHash, ThreatList};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    /// `listed` is the hash of the list entry that matched (the domain or one of its parents).
    Block {
        listed: DomainHash,
    },
}

/// Checks the domain and each parent against the list (CO-2).
/// An official domain at any level wins over a block: a false positive is the worst bug.
pub fn match_domain(list: &ThreatList, domain: &Domain) -> Verdict {
    let mut listed = None;
    for name in domain.self_and_parents() {
        let hash = DomainHash::of(name);
        if list.is_exception(hash) {
            return Verdict::Allow;
        }
        if listed.is_none() && list.is_blocked(hash) {
            listed = Some(hash);
        }
    }
    listed.map_or(Verdict::Allow, |listed| Verdict::Block { listed })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DomainError;

    fn hash(name: &str) -> DomainHash {
        DomainHash::of(name)
    }

    fn verdict(list: &ThreatList, input: &str) -> Result<Verdict, DomainError> {
        Domain::parse(input).map(|domain| match_domain(list, &domain))
    }

    #[test]
    fn blocks_a_listed_domain() {
        let list = ThreatList::new(vec![hash("falso.test")], vec![]);
        assert_eq!(
            verdict(&list, "falso.test"),
            Ok(Verdict::Block {
                listed: hash("falso.test")
            })
        );
    }

    #[test]
    fn blocks_subdomains_of_a_listed_domain_and_reports_the_listed_entry() {
        let list = ThreatList::new(vec![hash("falso.test")], vec![]);
        assert_eq!(
            verdict(&list, "Login.Pagos.FALSO.test."),
            Ok(Verdict::Block {
                listed: hash("falso.test")
            })
        );
    }

    #[test]
    fn allows_an_unlisted_domain() {
        let list = ThreatList::new(vec![hash("falso.test")], vec![]);
        assert_eq!(verdict(&list, "example.com"), Ok(Verdict::Allow));
        assert_eq!(verdict(&list, "nofalso.test"), Ok(Verdict::Allow));
    }

    #[test]
    fn does_not_block_the_parent_of_a_listed_subdomain() {
        let list = ThreatList::new(vec![hash("estafa.plataforma.test")], vec![]);
        assert_eq!(verdict(&list, "plataforma.test"), Ok(Verdict::Allow));
        assert_eq!(verdict(&list, "otro.plataforma.test"), Ok(Verdict::Allow));
    }

    #[test]
    fn an_official_parent_wins_over_a_listed_subdomain() {
        let list = ThreatList::new(vec![hash("pagos.banco.test")], vec![hash("banco.test")]);
        assert_eq!(verdict(&list, "pagos.banco.test"), Ok(Verdict::Allow));
    }

    #[test]
    fn an_official_subdomain_wins_over_a_listed_parent() {
        let list = ThreatList::new(
            vec![hash("plataforma.test")],
            vec![hash("banco.plataforma.test")],
        );
        assert_eq!(verdict(&list, "banco.plataforma.test"), Ok(Verdict::Allow));
        assert_eq!(
            verdict(&list, "estafa.plataforma.test"),
            Ok(Verdict::Block {
                listed: hash("plataforma.test")
            })
        );
    }

    #[test]
    fn matches_unicode_input_against_its_punycode_entry() {
        let list = ThreatList::new(vec![hash("xn--bancoaejo-q6a.com")], vec![]);
        assert_eq!(
            verdict(&list, "bancoañejo.com"),
            Ok(Verdict::Block {
                listed: hash("xn--bancoaejo-q6a.com")
            })
        );
    }

    #[test]
    fn an_empty_list_allows_everything() {
        assert_eq!(
            verdict(&ThreatList::default(), "falso.test"),
            Ok(Verdict::Allow)
        );
    }
}
