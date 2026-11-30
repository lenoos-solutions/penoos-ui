//! Frame pacing and energy budgets.

/// Frame metrics.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Milliseconds.
    pub ms: f64,
    /// CPU milliseconds.
    pub cpu_ms: f64,
    /// GPU milliseconds.
    pub gpu_ms: f64,
    /// Dropped frames in this window.
    pub dropped: u32,
    /// Energy in millijoules.
    pub energy_mj: f64,
}

/// Budget thresholds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget {
    /// Frame time in milliseconds.
    pub frame_ms: f64,
    /// Maximum dropped frames in the window.
    pub dropped: u32,
    /// Maximum energy in millijoules.
    pub energy_mj: f64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            frame_ms: 16.67,
            dropped: 1,
            energy_mj: 100.0,
        }
    }
}

/// Whether a frame and its window stay within budget.
#[derive(Clone, Debug, PartialEq)]
pub struct Result {
    /// Whether frame time stayed inside the budget.
    pub frame_ok: bool,
    /// Whether dropped frames stayed inside the budget.
    pub dropped_ok: bool,
    /// Whether energy stayed inside the budget.
    pub energy_ok: bool,
}

impl Result {
    /// Returns true when every budget holds.
    pub fn passed(&self) -> bool {
        self.frame_ok && self.dropped_ok && self.energy_ok
    }
}

/// Checks `frame` against `budget`.
pub fn check(frame: &Frame, budget: Budget) -> Result {
    Result {
        frame_ok: frame.ms.is_finite() && frame.ms <= budget.frame_ms,
        dropped_ok: frame.dropped <= budget.dropped,
        energy_ok: frame.energy_mj.is_finite() && frame.energy_mj <= budget.energy_mj,
    }
}

/// Counts missed key frames in a list.
pub fn missed_key_frames(frames: &[Frame]) -> u32 {
    frames.iter().map(|f| f.dropped).sum()
}
