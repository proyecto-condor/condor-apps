use crate::ThreatList;

/// A whole list as published: its version, when it was published and its entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListSnapshot {
    pub version: u64,
    /// Unix time in seconds.
    pub published_at: u64,
    pub list: ThreatList,
}

impl ListSnapshot {
    /// Only a newer version replaces the list in use; any version replaces no list at all.
    pub fn replaces(&self, current_version: Option<u64>) -> bool {
        current_version.is_none_or(|current| self.version > current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(version: u64) -> ListSnapshot {
        ListSnapshot {
            version,
            ..ListSnapshot::default()
        }
    }

    #[test]
    fn a_newer_version_replaces_the_current_one() {
        assert!(version(4).replaces(Some(3)));
    }

    #[test]
    fn the_same_or_an_older_version_does_not() {
        assert!(!version(3).replaces(Some(3)));
        assert!(!version(2).replaces(Some(3)));
    }

    #[test]
    fn any_version_replaces_no_list() {
        assert!(version(0).replaces(None));
    }
}
