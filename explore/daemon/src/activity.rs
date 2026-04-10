use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::time::interval;
use tracing::{info, warn};

#[derive(Clone)]
pub struct ActivityTracker {
    last_activity: Arc<AtomicU64>,
    idle_timeout_secs: u64,
}

impl ActivityTracker {
    pub fn new(idle_timeout_hours: u64) -> Self {
        let idle_timeout_secs = idle_timeout_hours * 3600;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            last_activity: Arc::new(AtomicU64::new(now)),
            idle_timeout_secs,
        }
    }

    pub fn record_activity(&self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_activity.store(now, Ordering::SeqCst);
    }

    pub fn seconds_since_activity(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let last = self.last_activity.load(Ordering::SeqCst);
        now.saturating_sub(last)
    }

    pub fn is_idle(&self) -> bool {
        if self.idle_timeout_secs == 0 {
            return false;
        }
        self.seconds_since_activity() >= self.idle_timeout_secs
    }

    pub fn idle_timeout_secs(&self) -> u64 {
        self.idle_timeout_secs
    }

    pub async fn start_monitoring<F>(&self, on_idle: F)
    where
        F: Fn() + Send + 'static,
    {
        if self.idle_timeout_secs == 0 {
            info!("Idle timeout disabled, not starting monitor");
            return;
        }

        let tracker = self.clone();
        let check_interval = Duration::from_secs(60);

        tokio::spawn(async move {
            let mut interval = interval(check_interval);

            loop {
                interval.tick().await;

                let idle_secs = tracker.seconds_since_activity();
                let remaining = tracker.idle_timeout_secs.saturating_sub(idle_secs);

                if remaining < 3600 && remaining > 0 {
                    warn!(
                        "Server will auto-sleep in {} minutes due to inactivity",
                        remaining / 60
                    );
                }

                if tracker.is_idle() {
                    warn!(
                        "Server has been idle for {} hours, initiating auto-sleep",
                        tracker.idle_timeout_secs / 3600
                    );
                    on_idle();
                    break;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_activity_tracking() {
        let tracker = ActivityTracker::new(1); // 1 hour timeout

        assert!(!tracker.is_idle());

        tracker.record_activity();
        assert!(tracker.seconds_since_activity() < 2);
    }

    #[test]
    fn test_zero_timeout_never_idle() {
        let tracker = ActivityTracker::new(0);
        assert!(!tracker.is_idle());
    }
}
