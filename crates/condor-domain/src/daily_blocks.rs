const SECONDS_PER_DAY: i64 = 86_400;

/// Blocks counted during the current local day. The count starts again at local midnight.
/// Times are local: Unix seconds plus the device's UTC offset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DailyBlocks {
    day: i64,
    count: u32,
}

impl DailyBlocks {
    pub fn record(&mut self, local_seconds: i64) {
        let day = day_of(local_seconds);
        if day != self.day {
            *self = Self { day, count: 0 };
        }
        self.count = self.count.saturating_add(1);
    }

    pub fn today(&self, local_seconds: i64) -> u32 {
        if day_of(local_seconds) == self.day {
            self.count
        } else {
            0
        }
    }
}

fn day_of(local_seconds: i64) -> i64 {
    local_seconds.div_euclid(SECONDS_PER_DAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: i64 = 20_000 * SECONDS_PER_DAY + 43_200;

    #[test]
    fn counts_blocks_of_the_same_day() {
        let mut blocks = DailyBlocks::default();
        blocks.record(NOON);
        blocks.record(NOON + 3_600);
        assert_eq!(blocks.today(NOON + 7_200), 2);
    }

    #[test]
    fn starts_again_after_midnight() {
        let mut blocks = DailyBlocks::default();
        blocks.record(NOON);
        assert_eq!(blocks.today(NOON + SECONDS_PER_DAY), 0);

        blocks.record(NOON + SECONDS_PER_DAY);
        assert_eq!(blocks.today(NOON + SECONDS_PER_DAY), 1);
    }

    #[test]
    fn nothing_recorded_is_zero() {
        assert_eq!(DailyBlocks::default().today(NOON), 0);
    }
}
