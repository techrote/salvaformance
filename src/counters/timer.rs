use std::fmt::{Display, Error, Formatter};

#[cfg(feature = "profiling")]
use web_time::Instant;

/// A timer measuring elapsed wall-clock seconds when the profiling feature is
/// enabled. Without that feature, all operations are no-ops.
#[derive(Copy, Clone, Debug, Default)]
pub struct Timer {
    #[cfg(feature = "profiling")]
    enabled: bool,
    #[cfg(feature = "profiling")]
    time: f64,
    #[cfg(feature = "profiling")]
    start: Option<Instant>,
}

impl Timer {
    /// Creates a new disabled timer initialized to zero.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Enables this timer.
    #[inline]
    pub fn enable(&mut self) {
        #[cfg(feature = "profiling")]
        {
            self.enabled = true;
        }
    }

    /// Disables this timer and discards any in-flight measurement.
    #[inline]
    pub fn disable(&mut self) {
        #[cfg(feature = "profiling")]
        {
            self.enabled = false;
            self.start = None;
        }
    }

    /// Resets the accumulated time and any in-flight measurement.
    #[inline]
    pub fn reset(&mut self) {
        #[cfg(feature = "profiling")]
        {
            self.time = 0.0;
            self.start = None;
        }
    }

    /// Starts a fresh measurement, replacing the accumulated time.
    #[inline]
    pub fn start(&mut self) {
        #[cfg(feature = "profiling")]
        if self.enabled {
            self.time = 0.0;
            self.start = Some(Instant::now());
        }
    }

    /// Pauses this timer, accumulating time since the last start or resume.
    #[inline]
    pub fn pause(&mut self) {
        #[cfg(feature = "profiling")]
        if self.enabled {
            if let Some(start) = self.start.take() {
                self.time += start.elapsed().as_secs_f64();
            }
        }
    }

    /// Resumes timing without discarding the accumulated time.
    #[inline]
    pub fn resume(&mut self) {
        #[cfg(feature = "profiling")]
        if self.enabled && self.start.is_none() {
            self.start = Some(Instant::now());
        }
    }

    /// The accumulated elapsed time in seconds, excluding an in-flight interval.
    #[inline]
    pub fn time(&self) -> f64 {
        #[cfg(feature = "profiling")]
        {
            self.time
        }
        #[cfg(not(feature = "profiling"))]
        {
            0.0
        }
    }
}

impl Display for Timer {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
        write!(f, "{}s", self.time())
    }
}

#[cfg(test)]
mod tests {
    use super::Timer;

    #[test]
    fn disabled_and_reset_are_zero() {
        let mut timer = Timer::new();
        timer.start();
        timer.pause();
        assert_eq!(timer.time(), 0.0);
        timer.enable();
        timer.start();
        timer.reset();
        timer.pause();
        assert_eq!(timer.time(), 0.0);
        timer.disable();
        timer.resume();
        timer.pause();
        assert_eq!(timer.time(), 0.0);
    }

    #[cfg(all(feature = "profiling", not(target_arch = "wasm32")))]
    #[test]
    fn accumulates_paused_intervals() {
        let mut timer = Timer::new();
        timer.enable();
        timer.start();
        std::thread::sleep(std::time::Duration::from_millis(2));
        timer.pause();
        let first = timer.time();
        assert!(first > 0.0);
        timer.pause();
        assert_eq!(timer.time(), first);
        timer.resume();
        std::thread::sleep(std::time::Duration::from_millis(2));
        timer.pause();
        assert!(timer.time() > first);
    }

    #[cfg(not(feature = "profiling"))]
    #[test]
    fn no_storage_when_disabled_at_compile_time() {
        assert_eq!(std::mem::size_of::<Timer>(), 0);
    }
}
