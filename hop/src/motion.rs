//! How a trackpad swipe becomes actions: the motion model of niri's touchpad gestures (and
//! GNOME's, both after Apple's "Designing Fluid Interfaces"), for a desktop that cannot draw
//! the motion itself.
//!
//!   - The position follows the fingers 1:1. A workspace is STEP of finger travel, as in niri.
//!   - The axis is chosen after LOCK of travel and kept, so a swipe never changes its mind.
//!   - Sideways swipes act while the fingers move: each STEP crossed switches one workspace,
//!     and coming back a whole STEP switches back. So you can sweep across several workspaces
//!     in one swipe, or change your mind, as on a Mac.
//!   - At the end the velocity of the last 150 ms is projected to where the motion would come
//!     to rest (deceleration 0.997 per ms). Past half a STEP, it counts: a short quick flick
//!     works, a slow nudge does not, and a swipe that was going back is taken back.
//!   - Up and down open things (Spaces, the window picker, the launcher), which cannot be
//!     undone halfway: they act once, at a full STEP while moving or by projection at the end.
//!
//! Units are libinput's unaccelerated gesture deltas: 1000 per inch, so STEP is 7.6 mm.

use std::collections::VecDeque;

/// Finger travel for one workspace (niri's WORKSPACE_GESTURE_MOVEMENT).
pub const STEP: f32 = 300.0;
/// Travel before the axis is decided (niri: 16).
const LOCK: f32 = 16.0;
/// Velocity is measured over this much of the end of the swipe (niri, GNOME).
const HISTORY_MS: u32 = 150;
/// Velocity kept per millisecond while coasting (niri's DECELERATION_TOUCHPAD).
const DECELERATION: f64 = 0.997;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Sideways,
    Vertical,
}

#[derive(Debug)]
pub struct Swipe {
    pub fingers: u32,
    axis: Option<Axis>,
    /// travel before the axis is decided
    cx: f32,
    cy: f32,
    /// travel along the axis: negative is left or up
    pos: f32,
    /// (time in ms, delta along the axis)
    history: VecDeque<(u32, f32)>,
    /// steps acted on so far, signed like pos
    done: i32,
}

/// What a step means: the direction the fingers went.
pub fn dir(axis: Axis, sign: i32) -> &'static str {
    match (axis, sign < 0) {
        (Axis::Sideways, true) => "left",
        (Axis::Sideways, false) => "right",
        (Axis::Vertical, true) => "up",
        (Axis::Vertical, false) => "down",
    }
}

impl Swipe {
    pub fn new(fingers: u32) -> Self {
        Swipe { fingers, axis: None, cx: 0.0, cy: 0.0, pos: 0.0, history: VecDeque::new(), done: 0 }
    }

    pub fn axis(&self) -> Option<Axis> {
        self.axis
    }

    /// Fingers moved by (dx, dy) at time t (ms). Returns the directions to act on now.
    pub fn update(&mut self, t: u32, dx: f32, dy: f32) -> Vec<&'static str> {
        let axis = match self.axis {
            Some(a) => a,
            None => {
                self.cx += dx;
                self.cy += dy;
                if self.cx.hypot(self.cy) < LOCK {
                    return Vec::new();
                }
                let a = if self.cx.abs() > self.cy.abs() { Axis::Sideways } else { Axis::Vertical };
                self.axis = Some(a);
                // the travel so far counts, as one event
                let d = if a == Axis::Sideways { self.cx } else { self.cy };
                self.push(t, d);
                return self.steps_now(a);
            }
        };
        self.push(t, if axis == Axis::Sideways { dx } else { dy });
        self.steps_now(axis)
    }

    /// The fingers lifted at time t. Returns the directions to act on.
    pub fn end(&mut self, t: u32, cancelled: bool) -> Vec<&'static str> {
        let Some(axis) = self.axis else { return Vec::new() };
        if cancelled {
            return Vec::new();
        }
        // time the fingers rested before lifting slows the swipe down (niri does the same)
        self.push(t, 0.0);
        let target = (self.projected() / STEP).round() as i32;
        match axis {
            // one more or one back at most: the projection is a guess
            Axis::Sideways => self.walk_to(axis, target.clamp(self.done - 1, self.done + 1)),
            Axis::Vertical if self.done == 0 => self.walk_to(axis, target.clamp(-1, 1)),
            Axis::Vertical => Vec::new(),
        }
    }

    fn push(&mut self, t: u32, d: f32) {
        if let Some(&(last, _)) = self.history.back()
            && t.wrapping_sub(last) > u32::MAX / 2
        {
            return; // older than the last event
        }
        self.history.push_back((t, d));
        self.pos += d;
        while let Some(&(first, _)) = self.history.front() {
            if t.wrapping_sub(first) <= HISTORY_MS {
                break;
            }
            self.history.pop_front();
        }
    }

    /// Units per ms over the history.
    fn velocity(&self) -> f32 {
        let (Some(&(first, _)), Some(&(last, _))) = (self.history.front(), self.history.back()) else {
            return 0.0;
        };
        let ms = last.wrapping_sub(first);
        if ms == 0 {
            return 0.0;
        }
        self.history.iter().map(|e| e.1).sum::<f32>() / ms as f32
    }

    /// Where the motion would come to rest.
    fn projected(&self) -> f32 {
        // the integral of v * DECELERATION^t over t from 0 to infinity
        self.pos + self.velocity() * (-1.0 / DECELERATION.ln()) as f32
    }

    fn steps_now(&mut self, axis: Axis) -> Vec<&'static str> {
        match axis {
            // a whole STEP to go on, a whole STEP back to undo it
            Axis::Sideways => {
                let mut target = self.done;
                while self.pos >= (target + 1) as f32 * STEP {
                    target += 1;
                }
                while self.pos <= (target - 1) as f32 * STEP {
                    target -= 1;
                }
                self.walk_to(axis, target)
            }
            Axis::Vertical if self.done == 0 && self.pos.abs() >= STEP => {
                self.walk_to(axis, self.pos.signum() as i32)
            }
            Axis::Vertical => Vec::new(),
        }
    }

    fn walk_to(&mut self, axis: Axis, target: i32) -> Vec<&'static str> {
        let mut out = Vec::new();
        while self.done != target {
            let s = (target - self.done).signum();
            out.push(dir(axis, s));
            self.done += s;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A swipe of `total` along x (or y) over `ms`, in 8 ms events (a 125 Hz pad), then a rest
    /// of `rest` ms before lifting. Returns everything acted on, in order.
    fn run(fingers_y: bool, total: f32, ms: u32, rest: u32) -> Vec<&'static str> {
        let mut s = Swipe::new(3);
        let n = (ms / 8).max(1);
        let mut out = Vec::new();
        for i in 1..=n {
            let d = total / n as f32;
            let (dx, dy) = if fingers_y { (d * 0.1, d) } else { (d, d * 0.1) };
            out.extend(s.update(i * 8, dx, dy));
        }
        out.extend(s.end(n * 8 + rest, false));
        out
    }

    #[test]
    fn slow_nudge_does_nothing() {
        // 1.5 mm over half a second
        assert!(run(false, -60.0, 500, 0).is_empty());
    }

    #[test]
    fn slow_swipe_past_half_a_step_counts() {
        assert_eq!(run(false, -180.0, 600, 0), ["left"]);
    }

    #[test]
    fn quick_short_flick_counts() {
        // 2 mm in 40 ms: the projection carries it
        assert_eq!(run(false, 80.0, 40, 0), ["right"]);
    }

    #[test]
    fn resting_before_lifting_takes_the_flick_away() {
        assert!(run(false, 80.0, 40, 200).is_empty());
    }

    #[test]
    fn long_swipe_walks_several_workspaces_while_moving() {
        let mut s = Swipe::new(3);
        let mut seen = Vec::new();
        for i in 1..=70u32 {
            let got = s.update(i * 8, -10.0, 0.0);
            if !got.is_empty() {
                seen.push((i, got));
            }
        }
        // one at 300, one at 600, both before the fingers lift
        assert_eq!(seen, [(30, vec!["left"]), (60, vec!["left"])]);
        // a slow, resting finish adds nothing
        assert!(s.end(70 * 8 + 300, false).is_empty());
    }

    #[test]
    fn going_back_undoes() {
        let mut s = Swipe::new(3);
        let mut out = Vec::new();
        for i in 1..=32u32 {
            out.extend(s.update(i * 8, 10.0, 0.0));
        }
        assert_eq!(out, ["right"]);
        // back nearly to the start, still moving back when lifting
        for i in 33..=62u32 {
            out.extend(s.update(i * 8, -10.0, 0.0));
        }
        out.extend(s.end(63 * 8, false));
        assert_eq!(out, ["right", "left"]);
    }

    #[test]
    fn vertical_acts_once() {
        let mut s = Swipe::new(3);
        let mut out = Vec::new();
        for i in 1..=100u32 {
            out.extend(s.update(i * 8, 0.0, -10.0));
        }
        out.extend(s.end(101 * 8, false));
        assert_eq!(out, ["up"]);
        assert_eq!(run(true, 60.0, 30, 0), ["down"]);
        assert!(run(true, 60.0, 600, 0).is_empty());
    }

    #[test]
    fn axis_is_kept() {
        // starts sideways, then drifts down a lot: still a sideways swipe
        let mut s = Swipe::new(3);
        s.update(8, 20.0, 2.0);
        assert_eq!(s.axis(), Some(Axis::Sideways));
        let mut out = Vec::new();
        for i in 2..=40u32 {
            out.extend(s.update(i * 8, 10.0, 30.0));
        }
        assert_eq!(out, ["right"]);
    }

    #[test]
    fn cancelled_or_tiny_does_nothing() {
        let mut s = Swipe::new(3);
        assert!(s.update(8, 5.0, 5.0).is_empty());
        assert!(s.end(16, false).is_empty());
        let mut s = Swipe::new(3);
        for i in 1..=10u32 {
            s.update(i * 8, 12.0, 0.0);
        }
        assert!(s.end(88, true).is_empty());
    }

    #[test]
    fn clock_wrap() {
        let mut s = Swipe::new(3);
        let t0 = u32::MAX - 20;
        let mut out = Vec::new();
        for i in 0..10u32 {
            out.extend(s.update(t0.wrapping_add(i * 8), 9.0, 0.0));
        }
        out.extend(s.end(t0.wrapping_add(80), false));
        assert_eq!(out, ["right"]);
    }
}
