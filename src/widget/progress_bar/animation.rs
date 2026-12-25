use crate::anim::smootherstep;
use iced::Rectangle;
use iced::advanced::Shell;
use iced::time::Instant;
use std::time::Duration;

const LAG: f32 = 0.1;

/// The time between two frames of an indeterminate bar. Each frame draws the window again,
/// so it does not follow the display. A little less than three refreshes at 90 Hz, or two
/// at 60 Hz, so that a frame is not one refresh late.
const FRAME_INTERVAL: Duration = Duration::from_millis(30);

/// Requests the next frame of an indeterminate bar, unless it is scrolled out of view.
/// Scrolling draws the window again, which continues the animation.
pub fn request_frame<Message>(
    shell: &mut Shell<'_, Message>,
    bounds: Rectangle,
    viewport: &Rectangle,
    now: Instant,
) {
    if bounds.intersects(viewport) {
        shell.request_redraw_at(now + FRAME_INTERVAL);
    }
}

#[derive(Default)]
pub struct Progress {
    pub current: f32,
    last: Option<Instant>,
}

impl Progress {
    /// Chases `target` using exponential decay.
    /// Returns `true` if a redraw should be requested.
    pub fn update(&mut self, target: f32, now: Instant) -> bool {
        // Don't animate on start
        let Some(last) = self.last else {
            self.current = target;
            self.last = Some(now);
            return false;
        };

        let dt = (now - last).as_secs_f32().min(1.0 / 60.0);
        self.last = Some(now);
        let diff = target - self.current;

        if diff.abs() > 0.001 {
            self.current += diff * (1.0 - (-dt / LAG).exp());
            true
        } else {
            self.current = target;
            false
        }
    }
}

#[derive(Clone, Copy)]
pub struct Animation {
    expanding: bool,
    start: Instant,
    last: Instant,
    offset: u32,
}

impl Default for Animation {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            expanding: true,
            start: now,
            last: now,
            offset: 0,
        }
    }
}

impl Animation {
    pub fn timed_transition(
        &self,
        cycle_duration: Duration,
        period: Duration,
        wrap: f32,
        now: Instant,
    ) -> Self {
        let additional =
            ((now - self.last).as_secs_f32() / period.as_secs_f32() * u32::MAX as f32) as u32;
        let new_offset = self.offset.wrapping_add(additional);

        if !cycle_duration.is_zero() && now.duration_since(self.start) > cycle_duration {
            let offset = if self.expanding {
                new_offset
            } else {
                new_offset.wrapping_add((wrap * u32::MAX as f32) as u32)
            };
            Self {
                expanding: !self.expanding,
                start: now,
                last: now,
                offset,
            }
        } else {
            Self {
                last: now,
                offset: new_offset,
                ..*self
            }
        }
    }

    pub fn bar_positions(&self, cycle_duration: Duration, min: f32, wrap: f32) -> (f32, f32) {
        let offset = self.offset as f32 / u32::MAX as f32;
        let progress = if !cycle_duration.is_zero() {
            smootherstep(
                self.last.duration_since(self.start).as_secs_f32() / cycle_duration.as_secs_f32(),
            )
        } else {
            1.0
        };
        if self.expanding {
            (offset, offset + min + wrap * progress)
        } else {
            (offset + wrap * progress, offset + min + wrap)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::window::RedrawRequest;

    #[test]
    fn only_a_visible_bar_requests_frames() {
        let now = Instant::now();
        let viewport = Rectangle::new([0.0, 100.0].into(), [200.0, 200.0].into());
        let request = |y: f32| {
            let mut messages = Vec::<()>::new();
            let mut shell = Shell::new(&mut messages);
            let bounds = Rectangle::new([0.0, y].into(), [48.0, 48.0].into());
            request_frame(&mut shell, bounds, &viewport, now);
            shell.redraw_request()
        };

        assert_eq!(request(120.0), RedrawRequest::At(now + FRAME_INTERVAL));
        assert_eq!(request(0.0), RedrawRequest::Wait);
    }
}
