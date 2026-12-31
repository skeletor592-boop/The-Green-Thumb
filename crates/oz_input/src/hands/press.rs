//! One button over time: remembered presses, taps and holds.

/// Follows a button. Call [`Press::update`] once a frame (or a simulation step).
#[derive(Clone, Copy, Debug)]
pub struct Press {
    held: bool,
    /// Seconds it has been down, and since it last went down.
    down_for: f32,
    since: f32,
    /// How long the last press lasted, on the frame it ends.
    ended: Option<f32>,
    taken: bool,
}

impl Default for Press {
    fn default() -> Self {
        Self { held: false, down_for: 0.0, since: f32::INFINITY, ended: None, taken: true }
    }
}

impl Press {
    /// `hit` is a press this frame, even one already over: it is never missed.
    pub fn update(&mut self, down: bool, hit: bool, dt: f32) {
        self.since += dt;
        self.ended = None;
        if hit || down && !self.held {
            (self.since, self.down_for, self.taken) = (0.0, 0.0, false);
            if !down {
                self.ended = Some(0.0);
            }
        } else if down {
            self.down_for += dt;
        } else if self.held {
            self.ended = Some(self.down_for);
        }
        self.held = down;
    }

    pub fn held(&self) -> bool {
        self.held
    }

    pub fn held_for(&self) -> f32 {
        if self.held { self.down_for } else { 0.0 }
    }

    /// A press in the last `window` seconds that nothing has used yet. This is the input
    /// buffer: an attack asked for just before the last one ends still comes out.
    pub fn waiting(&self, window: f32) -> bool {
        !self.taken && self.since <= window
    }

    /// Uses a waiting press up.
    pub fn take(&mut self, window: f32) -> bool {
        let waiting = self.waiting(window);
        self.taken |= waiting;
        waiting
    }

    /// Forgets the press, used or not.
    pub fn clear(&mut self) {
        self.taken = true;
    }

    /// Let go this frame, within `limit` seconds.
    pub fn tapped(&self, limit: f32) -> bool {
        self.ended.is_some_and(|lasted| lasted < limit)
    }

    /// Has just now been down for `limit` seconds: true for one frame only.
    pub fn reached(&self, limit: f32, dt: f32) -> bool {
        self.held && self.down_for >= limit && self.down_for - dt < limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn an_early_press_waits_and_is_used_once() {
        let mut p = Press::default();
        assert!(!p.waiting(0.2));
        p.update(true, true, DT);
        for _ in 0..6 {
            p.update(false, false, DT);
        }
        assert!(p.take(0.2));
        assert!(!p.take(0.2));
        // Too early is too early.
        p.update(true, true, DT);
        for _ in 0..30 {
            p.update(false, false, DT);
        }
        assert!(!p.take(0.2));
    }

    #[test]
    fn a_tap_is_not_a_hold() {
        let mut p = Press::default();
        for _ in 0..5 {
            p.update(true, false, DT);
        }
        p.update(false, false, DT);
        assert!(p.tapped(0.3));
        let mut reached = 0;
        for _ in 0..40 {
            p.update(true, false, DT);
            reached += u32::from(p.reached(0.3, DT));
        }
        assert_eq!(reached, 1);
        p.update(false, false, DT);
        assert!(!p.tapped(0.3));
    }

    #[test]
    fn a_press_shorter_than_a_frame_still_counts() {
        let mut p = Press::default();
        p.update(false, true, DT);
        assert!(p.tapped(0.3) && p.take(0.1));
    }
}
