const SECONDS_PER_HOUR: u64 = 3_600;

/// The start of the hour `unix_seconds` falls in: all the time precision that ever leaves the
/// device (CO-5).
pub fn start_of_hour(unix_seconds: u64) -> u64 {
    unix_seconds - unix_seconds % SECONDS_PER_HOUR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_hour() {
        for (seconds, hour) in [(0, 0), (3599, 0), (3600, 3600), (7265, 7200)] {
            assert_eq!(start_of_hour(seconds), hour);
        }
    }
}
