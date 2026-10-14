//! Fixed-capacity telemetry ring. Insert and read-latest are O(1).

use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySample {
    pub cpu_percent: f64,
    pub memory_percent: f64,
    pub disk_percent: f64,
    pub network_rx_kbps: f64,
    pub network_tx_kbps: f64,
    pub timestamp_ms: u64,
}

#[derive(Debug)]
pub struct RingBuffer {
    capacity: usize,
    slots: Vec<Option<TelemetrySample>>,
    head: usize,
    len: usize,
}

impl RingBuffer {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0);
        Self {
            capacity,
            slots: vec![None; capacity],
            head: 0,
            len: 0,
        }
    }

    /// O(1) time, O(capacity) space.
    pub fn push(&mut self, sample: TelemetrySample) {
        self.slots[self.head] = Some(sample);
        self.head = (self.head + 1) % self.capacity;
        if self.len < self.capacity {
            self.len += 1;
        }
    }

    /// O(1).
    pub fn latest(&self) -> Option<&TelemetrySample> {
        if self.len == 0 {
            return None;
        }
        let idx = (self.head + self.capacity - 1) % self.capacity;
        self.slots[idx].as_ref()
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_millis() as u64
}

/// Returns true when the sample is older than `max_stale`.
pub fn is_stale(sample: &TelemetrySample, now_ms: u64, max_stale_ms: u64) -> bool {
    now_ms.saturating_sub(sample.timestamp_ms) > max_stale_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_overwrites_oldest() {
        let mut ring = RingBuffer::new(3);
        for i in 0..5 {
            ring.push(TelemetrySample {
                cpu_percent: i as f64,
                memory_percent: 0.0,
                disk_percent: 0.0,
                network_rx_kbps: 0.0,
                network_tx_kbps: 0.0,
                timestamp_ms: i,
            });
        }
        assert_eq!(ring.len(), 3);
        assert_eq!(ring.latest().unwrap().cpu_percent, 4.0);
    }
}
