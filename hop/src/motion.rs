//! How a trackpad swipe becomes actions: the motion model of niri's touchpad gestures (and
//! GNOME's, both after Apple's "Designing Fluid Interfaces"), for a desktop that cannot draw
//! the motion itself.
//!
//!   - The position follows the fingers 1:1. A workspace is STEP of finger travel.
//!   - The axis is chosen once one direction clearly leads (1.5 times the other, after 1 mm),
//!     and kept, so a wobbly start is not misread and a swipe never changes its mind.
//!   - One swipe moves one workspace at most, either way from where it started, as on a Mac
//!     and in niri (which clamps a touchpad swipe the same way). Sideways it happens while the
//!     fingers move, once a STEP is crossed; coming back across the start takes it back.
//!   - At the end the velocity of the last 150 ms is projected to where the motion would come
//!     to rest (deceleration 0.997 per ms). Past half a STEP, it counts: a short quick flick
//!     works (from 3 mm), a slow nudge does not, and a swipe that was going back is taken back.
//!   - Up and down open things (Spaces, the window picker, the launcher), which cannot be
//!     undone halfway: they act once, at a full STEP while moving or by projection at the end.
//!
//! Units are libinput's unaccelerated gesture deltas: 1000 per inch (39.4 per mm).
//!
//! STEP is 20 mm, not niri's 7.6 mm: measured swipes on a real trackpad cover 13 to 22 % of it
//! in 200 to 320 ms (OpenGestures' recordings), 16 to 27 mm on this 123 mm pad. niri can use
//! 7.6 mm because it draws the motion and rubber-bands past one workspace; without a picture
//! to follow, 20 mm puts the switch at the end of an ordinary swipe, not at its start.

use std::collections::VecDeque;

/// Finger travel for one workspace: 20 mm.
pub const STEP: f32 = 800.0;
/// Travel before the axis can be decided (1 mm); it is decided when one axis leads by
/// DOMINANCE, or at 4 x LOCK in any case.
const LOCK: f32 = 40.0;
const DOMINANCE: f32 = 1.5;
/// Less travel than this (3 mm) never acts, however fast: a touch, not a swipe.
const MIN_TRAVEL: f32 = 120.0;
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
    /// time of the first movement, so the speed counts from the start
    t0: Option<u32>,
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
        Swipe { fingers, axis: None, cx: 0.0, cy: 0.0, pos: 0.0, history: VecDeque::new(), done: 0, t0: None }
    }

    pub fn axis(&self) -> Option<Axis> {
        self.axis
    }

    /// Fingers moved by (dx, dy) at time t (ms). Returns the directions to act on now.
    pub fn update(&mut self, t: u32, dx: f32, dy: f32) -> Vec<&'static str> {
        let axis = match self.axis {
            Some(a) => a,
            None => {
                let t0 = *self.t0.get_or_insert(t);
                self.cx += dx;
                self.cy += dy;
                let (ax, ay) = (self.cx.abs(), self.cy.abs());
                let travel = self.cx.hypot(self.cy);
                let clear = ax >= ay * DOMINANCE || ay >= ax * DOMINANCE;
                if travel < LOCK || (!clear && travel < 4.0 * LOCK) {
                    return Vec::new();
                }
                let a = if ax > ay { Axis::Sideways } else { Axis::Vertical };
                self.axis = Some(a);
                // the travel so far counts, spread from the first movement to now
                let d = if a == Axis::Sideways { self.cx } else { self.cy };
                if t0 != t {
                    self.push(t0, 0.0);
                }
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
        if self.done == 0 && self.pos.abs() < MIN_TRAVEL {
            return Vec::new();
        }
        let target = (self.projected() / STEP).round() as i32;
        match axis {
            Axis::Sideways => self.walk_to(axis, target.clamp(-1, 1)),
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
            // a STEP out to go, back across the start to undo it
            Axis::Sideways => {
                let target = if self.pos >= STEP {
                    1
                } else if self.pos <= -STEP {
                    -1
                } else if (self.done > 0 && self.pos <= 0.0) || (self.done < 0 && self.pos >= 0.0) {
                    0
                } else {
                    self.done
                };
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
        // 4 mm over 0.8 s
        assert!(run(false, -160.0, 800, 0).is_empty());
    }

    #[test]
    fn slow_swipe_past_half_a_step_counts() {
        // 12 mm over 0.6 s
        assert_eq!(run(false, -480.0, 600, 0), ["left"]);
    }

    #[test]
    fn quick_short_flick_counts() {
        // 5 mm in 60 ms: the projection carries it
        assert_eq!(run(false, 200.0, 60, 0), ["right"]);
        // but 2 mm is a touch, however fast
        assert!(run(false, 80.0, 40, 0).is_empty());
    }

    #[test]
    fn resting_before_lifting_takes_the_flick_away() {
        assert!(run(false, 200.0, 60, 200).is_empty());
    }

    #[test]
    fn long_swipe_moves_one_workspace_while_moving() {
        let mut s = Swipe::new(3);
        let mut seen = Vec::new();
        for i in 1..=180u32 {
            let got = s.update(i * 8, -10.0, 0.0);
            if !got.is_empty() {
                seen.push((i, got));
            }
        }
        // at 20 mm, before the fingers lift, and only once
        assert_eq!(seen, [(80, vec!["left"])]);
        // a fast finish adds nothing either
        assert!(s.end(181 * 8, false).is_empty());
    }

    #[test]
    fn going_back_undoes() {
        let mut s = Swipe::new(3);
        let mut out = Vec::new();
        for i in 1..=82u32 {
            out.extend(s.update(i * 8, 10.0, 0.0));
        }
        assert_eq!(out, ["right"]);
        // back nearly to the start, still moving back when lifting
        for i in 83..=162u32 {
            out.extend(s.update(i * 8, -10.0, 0.0));
        }
        out.extend(s.end(163 * 8, false));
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
        assert_eq!(run(true, 200.0, 60, 0), ["down"]);
        assert!(run(true, 200.0, 1000, 0).is_empty());
    }

    #[test]
    fn axis_is_kept() {
        // starts sideways, then drifts down a lot: still a sideways swipe
        let mut s = Swipe::new(3);
        s.update(8, 45.0, 3.0);
        assert_eq!(s.axis(), Some(Axis::Sideways));
        let mut out = Vec::new();
        for i in 2..=80u32 {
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
    fn wobbly_start_waits_for_a_clear_direction() {
        let mut s = Swipe::new(3);
        // 1.4 mm diagonal: not decided yet
        s.update(8, 40.0, 38.0);
        assert_eq!(s.axis(), None);
        // then clearly sideways
        s.update(16, 60.0, 2.0);
        assert_eq!(s.axis(), Some(Axis::Sideways));
    }

    #[test]
    fn clock_wrap() {
        let mut s = Swipe::new(3);
        let t0 = u32::MAX - 20;
        let mut out = Vec::new();
        for i in 0..10u32 {
            out.extend(s.update(t0.wrapping_add(i * 8), 30.0, 0.0));
        }
        out.extend(s.end(t0.wrapping_add(80), false));
        assert_eq!(out, ["right"]);
    }
}
