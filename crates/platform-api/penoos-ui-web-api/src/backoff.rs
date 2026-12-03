//! Reconnect delay policy for sockets and streams. It is pure and runs on every target.

/// Exponential backoff with a ceiling and an optional attempt limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconnectPolicy {
    base_ms: u64,
    max_ms: u64,
    max_attempts: Option<u32>,
}

impl ReconnectPolicy {
    /// Creates a policy. The delay for attempt `n` (0-based) is `base_ms * 2^n`, capped at `max_ms`.
    pub const fn new(base_ms: u64, max_ms: u64, max_attempts: Option<u32>) -> Self {
        Self {
            base_ms,
            max_ms,
            max_attempts,
        }
    }

    /// Returns the wait before retry `attempt` (0-based), or `None` once attempts are exhausted.
    pub fn delay_ms(&self, attempt: u32) -> Option<u64> {
        if self.max_attempts.is_some_and(|max| attempt >= max) {
            return None;
        }
        let factor = 1u64 << attempt.min(63);
        Some(self.base_ms.saturating_mul(factor).min(self.max_ms))
    }
}

impl Default for ReconnectPolicy {
    fn default() -> Self {
        Self::new(500, 30_000, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_until_capped() {
        let policy = ReconnectPolicy::new(500, 4_000, None);
        let delays: Vec<u64> = (0..5).filter_map(|n| policy.delay_ms(n)).collect();
        assert_eq!(delays, vec![500, 1_000, 2_000, 4_000, 4_000]);
    }

    #[test]
    fn stops_after_max_attempts() {
        let policy = ReconnectPolicy::new(100, 1_000, Some(2));
        assert_eq!(policy.delay_ms(1), Some(200));
        assert_eq!(policy.delay_ms(2), None);
    }

    #[test]
    fn large_attempt_does_not_overflow() {
        let policy = ReconnectPolicy::default();
        assert_eq!(policy.delay_ms(u32::MAX), Some(30_000));
    }
}
