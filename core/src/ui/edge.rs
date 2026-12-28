//! Bringing the hidden bar back over a full-screen app: rest the pointer on the screen edge where
//! the bar sits. All coordinates are physical pixels.

/// How long the pointer has to rest on the edge.
pub const HOLD_S: f64 = 0.3;
/// How long the bar stays once the pointer has left it.
pub const LINGER_S: f64 = 0.8;
/// Thickness of the sensitive strip.
const DEPTH: i32 = 2;

/// left, top, right, bottom.
pub type Box4 = (i32, i32, i32, i32);

/// The strip of `screen` nearest to `bar`, as wide as the bar plus `slack` on each side. `None`
/// when the bar sits away from every edge: resting there would be plain use of the app.
pub fn strip(screen: Box4, bar: Box4, slack: i32, near: i32) -> Option<Box4> {
    let (l, t, r, b) = screen;
    let gaps = [bar.1 - t, b - bar.3, bar.0 - l, r - bar.2];
    let (side, gap) = gaps.into_iter().enumerate().min_by_key(|(_, g)| *g)?;
    if gap > near {
        return None;
    }
    let (x0, x1) = ((bar.0 - slack).max(l), (bar.2 + slack).min(r));
    let (y0, y1) = ((bar.1 - slack).max(t), (bar.3 + slack).min(b));
    Some(match side {
        0 => (x0, t, x1, t + DEPTH),
        1 => (x0, b - DEPTH, x1, b),
        2 => (l, y0, l + DEPTH, y1),
        _ => (r - DEPTH, y0, r, y1),
    })
}

pub fn inside(b: Box4, x: i32, y: i32) -> bool {
    x >= b.0 && x < b.2 && y >= b.1 && y < b.3
}

/// Times both ways. After the bar hides, the pointer has to leave the edge before it counts again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edge {
    since: Option<f64>,
    left_at: Option<f64>,
    spent: bool,
}

impl Edge {
    /// While hidden: `true` once the pointer has rested on the edge long enough.
    pub fn resting(&mut self, on_edge: bool, now: f64) -> bool {
        if !on_edge {
            self.since = None;
            self.spent = false;
            return false;
        }
        if self.spent || now - *self.since.get_or_insert(now) < HOLD_S {
            return false;
        }
        *self = Self {
            spent: true,
            ..Self::default()
        };
        true
    }

    /// While shown: `true` once nobody has used the bar for a moment.
    pub fn unused(&mut self, in_use: bool, now: f64) -> bool {
        if in_use {
            self.left_at = None;
            return false;
        }
        now - *self.left_at.get_or_insert(now) >= LINGER_S
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Box4 = (0, 0, 1920, 1080);

    #[test]
    fn the_strip_lies_on_the_edge_the_bar_hangs_from() {
        assert_eq!(strip(SCREEN, (860, 0, 1060, 32), 40, 80), Some((820, 0, 1100, 2)));
        assert_eq!(strip(SCREEN, (860, 1000, 1060, 1032), 40, 80), Some((820, 1078, 1100, 1080)));
        assert_eq!(strip(SCREEN, (1882, 500, 1920, 588), 40, 80), Some((1918, 460, 1920, 628)));
        assert_eq!(strip(SCREEN, (0, 0, 200, 32), 40, 80), Some((0, 0, 240, 2)));
        assert_eq!(strip(SCREEN, (860, 500, 1060, 540), 40, 80), None);
        let second = (-1280, 0, 0, 1024);
        assert!(inside(strip(second, (-740, 0, -540, 32), 0, 80).unwrap(), -600, 0));
    }

    #[test]
    fn a_passing_pointer_does_nothing_and_a_resting_one_works_once() {
        let mut e = Edge::default();
        assert!(!e.resting(true, 1.0));
        assert!(!e.resting(false, 1.2));
        assert!(!e.resting(true, 1.4));
        assert!(!e.resting(true, 1.6));
        assert!(e.resting(true, 1.7));
        assert!(!e.resting(true, 9.0));
        assert!(!e.resting(false, 9.1));
        assert!(!e.resting(true, 9.2));
        assert!(e.resting(true, 9.5));
    }

    #[test]
    fn the_bar_waits_a_moment_after_the_pointer_left() {
        let mut e = Edge::default();
        assert!(!e.unused(true, 1.0));
        assert!(!e.unused(false, 1.1));
        assert!(!e.unused(true, 1.8));
        assert!(!e.unused(false, 2.0));
        assert!(e.unused(false, 2.9));
    }
}
