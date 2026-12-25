// Copyright 2025 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use std::os::raw::c_int;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const M_MMAP_THRESHOLD: c_int = -3;

unsafe extern "C" {
    fn malloc_trim(pad: usize);

    fn mallopt(param: c_int, value: c_int) -> c_int;
}

#[inline]
pub fn trim(pad: usize) {
    unsafe {
        malloc_trim(pad);
    }
}

/// Prevents glibc from hoarding memory via memory fragmentation.
#[inline]
pub fn limit_mmap_threshold(threshold: i32) {
    unsafe {
        mallopt(M_MMAP_THRESHOLD, threshold as c_int);
    }
}

/// Returns freed memory to the system when the application becomes quiet.
///
/// `malloc_trim` walks the whole heap, and the pages that it returns must be faulted in
/// again, so it must not run for each message or frame.
#[derive(Clone, Default)]
pub struct Trimmer {
    /// Set while a trim is waiting.
    activity: Arc<Mutex<Option<Activity>>>,
}

#[derive(Clone, Copy)]
struct Activity {
    first: Instant,
    last: Instant,
}

impl Trimmer {
    /// How long the application must be quiet before a trim.
    const QUIET: Duration = Duration::from_secs(2);
    /// The longest time that activity can put off a trim.
    const LONGEST: Duration = Duration::from_secs(15);

    /// Notes activity. Returns the trim to run in the background if none is waiting yet.
    pub fn activity(&self) -> Option<impl Future<Output = ()> + Send + 'static> {
        let trimmer = self.clone();
        self.note(Instant::now()).then(|| async move {
            #[cfg(any(feature = "tokio", feature = "smol"))]
            while let Some(wait) = trimmer.wait(Instant::now()) {
                sleep(wait).await;
            }
            // Without a timer, trim at once
            #[cfg(not(any(feature = "tokio", feature = "smol")))]
            trimmer.activity.lock().unwrap().take();
            trim(0);
        })
    }

    /// Returns `true` if no trim was waiting.
    fn note(&self, now: Instant) -> bool {
        let mut activity = self.activity.lock().unwrap();
        if let Some(activity) = activity.as_mut() {
            activity.last = now;
            return false;
        }
        *activity = Some(Activity {
            first: now,
            last: now,
        });
        true
    }

    #[cfg(any(test, feature = "tokio", feature = "smol"))]
    /// The time until the trim is due. When it is due, the next activity needs a new one.
    fn wait(&self, now: Instant) -> Option<Duration> {
        let mut activity = self.activity.lock().unwrap();
        let wait = activity.and_then(|Activity { first, last }| {
            (last + Self::QUIET)
                .min(first + Self::LONGEST)
                .checked_duration_since(now)
                .filter(|wait| !wait.is_zero())
        });
        if wait.is_none() {
            *activity = None;
        }
        wait
    }
}

#[cfg(any(feature = "tokio", feature = "smol"))]
async fn sleep(duration: Duration) {
    #[cfg(feature = "tokio")]
    tokio::time::sleep(duration).await;
    #[cfg(all(feature = "smol", not(feature = "tokio")))]
    smol::Timer::after(duration).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trim_waits_until_the_application_is_quiet() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let trimmer = Trimmer::default();

        assert!(trimmer.note(start));
        assert!(!trimmer.note(at(1500)));
        assert_eq!(trimmer.wait(at(2000)), Some(Duration::from_millis(1500)));
        assert_eq!(trimmer.wait(at(3500)), None);

        // The next activity needs a new trim
        assert!(trimmer.note(at(4000)));
    }

    #[test]
    fn constant_activity_does_not_put_off_a_trim_forever() {
        let start = Instant::now();
        let trimmer = Trimmer::default();
        trimmer.note(start);

        for second in 1..15 {
            let now = start + Duration::from_secs(second);
            assert!(!trimmer.note(now));
            assert!(trimmer.wait(now).is_some());
        }
        let now = start + Duration::from_secs(15);
        trimmer.note(now);
        assert_eq!(trimmer.wait(now), None);
    }
}
