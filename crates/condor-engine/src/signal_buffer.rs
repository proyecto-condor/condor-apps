use std::collections::VecDeque;

use condor_domain::BlockSignal;

/// Signals waiting to be sent. Bounded so a long time offline cannot grow memory: the oldest
/// is dropped.
#[derive(Debug)]
pub struct SignalBuffer {
    signals: VecDeque<BlockSignal>,
    capacity: usize,
}

impl SignalBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            signals: VecDeque::new(),
            capacity,
        }
    }

    pub fn len(&self) -> usize {
        self.signals.len()
    }

    pub fn is_empty(&self) -> bool {
        self.signals.is_empty()
    }

    pub(crate) fn push(&mut self, signal: BlockSignal) {
        self.signals.push_back(signal);
        while self.signals.len() > self.capacity {
            self.signals.pop_front();
        }
    }

    pub(crate) fn pending(&mut self) -> &[BlockSignal] {
        self.signals.make_contiguous()
    }

    pub(crate) fn clear(&mut self) {
        self.signals.clear();
    }
}
