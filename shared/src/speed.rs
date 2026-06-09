use std::time::{Duration, Instant};

/// How often [`SpeedMeter`] recomputes its rate.
const REFRESH_INTERVAL: Duration = Duration::from_millis(500);

/// Computes a transfer rate in bytes per second from a stream of cumulative
/// byte counts.
///
/// Used by the transfer routines so every front-end gets a consistent speed
/// straight from the progress updates. The rate is recomputed at most once per
/// [`REFRESH_INTERVAL`] so it stays readable instead of jumping on every chunk.
pub struct SpeedMeter {
    anchor: Option<(Instant, u64)>,
    speed: u64,
}

impl SpeedMeter {
    pub fn new() -> Self {
        Self {
            anchor: None,
            speed: 0,
        }
    }

    /// Records the latest cumulative byte count and returns the current rate in
    /// bytes per second. Safe to call on every chunk.
    pub fn update(&mut self, total_bytes: u64) -> u64 {
        let now = Instant::now();
        match self.anchor {
            Some((time, bytes)) => {
                let elapsed = now.duration_since(time);
                if elapsed >= REFRESH_INTERVAL {
                    self.speed =
                        (total_bytes.saturating_sub(bytes) as f64 / elapsed.as_secs_f64()) as u64;
                    self.anchor = Some((now, total_bytes));
                }
            }
            // The first sample only anchors the baseline; there is no rate yet.
            None => self.anchor = Some((now, total_bytes)),
        }
        self.speed
    }
}

impl Default for SpeedMeter {
    fn default() -> Self {
        Self::new()
    }
}
