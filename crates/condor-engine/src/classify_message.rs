use condor_domain::{ThreatList, Verdict, extract_links, match_domain};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageVerdict {
    Allow,
    /// A link in it goes to a listed site.
    Junk,
}

/// Offline, on the phone: a message is junk when any of its links is on the list. The text
/// is read here and nowhere else; nothing about it is kept.
pub fn classify_message(list: &ThreatList, text: &str) -> MessageVerdict {
    let listed = extract_links(text)
        .iter()
        .any(|link| matches!(match_domain(list, &link.domain), Verdict::Block { .. }));
    if listed {
        MessageVerdict::Junk
    } else {
        MessageVerdict::Allow
    }
}
