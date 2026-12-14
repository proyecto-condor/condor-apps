use condor_adapters::file_list_source::FileListSource;
use condor_adapters::file_list_store::FileListStore;
use condor_engine::{ListSource, ListStore, MessageVerdict as Verdict, classify_message};

/// What the SMS filter tells iOS about one message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MessageVerdict {
    Allow,
    Junk,
}

/// Offline: a message from an unknown sender is junk when one of its links is on the list.
/// Reads the list the tunnel keeps (`list_path`, read-only for the filter) or, before the
/// tunnel ever ran, the shipped one. Any failure allows the message.
#[uniffi::export]
pub fn classify_message_text(
    list_path: String,
    source_path: String,
    text: String,
) -> MessageVerdict {
    let snapshot = match FileListStore::new(list_path).load() {
        Ok(Some(snapshot)) => Some(snapshot),
        _ => FileListSource::new(source_path).fetch().ok(),
    };
    match snapshot.map(|snapshot| classify_message(&snapshot.list, &text)) {
        Some(Verdict::Junk) => MessageVerdict::Junk,
        Some(Verdict::Allow) | None => MessageVerdict::Allow,
    }
}
