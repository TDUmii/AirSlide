use std::collections::VecDeque;
pub const SENSITIVITY: [f32; 3] = [0.095, 0.075, 0.145];
#[derive(Default)]
pub struct Swipe {
    path: VecDeque<(i64, f32, f32)>,
    until: i64,
    missing: bool,
    released_at: Option<i64>,
}
impl Swipe {
    // A release sustained for 120ms lets a second deliberate swipe start earlier.
    pub fn feed(&mut self, t: i64, p: Option<(f32, f32, bool)>, threshold: f32) -> i32 {
        if t < self.until {
            if matches!(p, Some((_, _, true))) {
                self.released_at = None
            } else if t - *self.released_at.get_or_insert(t) >= 120 {
                self.until = self.until.min(t + 60)
            }
            return 0;
        }
        let (x, y) = match p {
            Some((x, y, true)) => (x, y),
            Some(_) => {
                self.path.clear();
                return 0;
            }
            None => {
                if self.missing {
                    self.path.clear()
                }
                self.missing = true;
                return 0;
            }
        };
        if let Some(&(last, a, b)) = self.path.back() {
            if t <= last
                || t - last > if self.missing { 170 } else { 210 }
                || (x - a).hypot(y - b) > 0.24
            {
                self.path.clear()
            }
        }
        self.missing = false;
        self.path.push_back((t, x, y));
        while self.path.front().is_some_and(|p| t - p.0 > 550) {
            self.path.pop_front();
        }
        // Evaluate suffixes so holding a hand still cannot dilute swipe velocity.
        let (mut travel, mut vertical, mut biggest) = (0f32, 0f32, 0f32);
        let (mut px, mut py) = (x, y);
        for &(start, a, b) in self.path.iter().rev().skip(1) {
            let step = (px - a).abs();
            travel += step;
            vertical += (py - b).abs();
            biggest = biggest.max(step);
            (px, py) = (a, b);
            let dt = t - start;
            let dx = x - a;
            let d = dx.abs();
            if dt < 55
                || d < threshold
                || d * 1000. < 0.25 * dt as f32
                || d < 1.35 * (y - b).abs()
                || d < 0.74 * travel
                || d < 0.85 * vertical
                || biggest > 0.87 * d
            {
                continue;
            }
            self.path.clear();
            self.until = t + 900;
            self.released_at = None;
            return if dx < 0. { 1 } else { -1 };
        }
        0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(seq: &[(f32, f32, bool)]) -> i32 {
        let mut s = Swipe::default();
        seq.iter()
            .enumerate()
            .map(|(i, p)| s.feed(i as i64 * 80, Some(*p), 0.12).abs())
            .sum()
    }
    #[test]
    fn directions_and_return() {
        for dir in [-1, 1] {
            let mut s = Swipe::default();
            let actions: Vec<_> = (0..10)
                .map(|i| {
                    s.feed(
                        i * 70,
                        Some((
                            0.5 - dir as f32 * (5 - (i - 5i64).abs()) as f32 * 0.05,
                            0.5,
                            true,
                        )),
                        0.12,
                    )
                })
                .filter(|&a| a != 0)
                .collect();
            assert_eq!(actions, [dir])
        }
    }
    #[test]
    fn reject_noise() {
        for (x, y, open) in [
            (0.01, 0., true),
            (0.04, 0.06, true),
            (0.05, 0., false),
            (0.3, 0., true),
        ] {
            assert_eq!(
                run(&(0..8)
                    .map(|i| (i as f32 * x, i as f32 * y, open))
                    .collect::<Vec<_>>()),
                0
            )
        }
    }
    #[test]
    fn interrupted() {
        let mut s = Swipe::default();
        for (i, x) in [0.2, 0.29, 0.32, 0.38, 0.42].into_iter().enumerate() {
            assert_eq!(s.feed(i as i64 * 75, Some((x, 0.5, i != 2)), 0.12), 0)
        }
    }
}

#[cfg(test)]
mod regression {
    use super::*;
    fn actions(xs: &[Option<f32>]) -> Vec<(i64, i32)> {
        let mut s = Swipe::default();
        xs.iter()
            .enumerate()
            .filter_map(|(i, x)| {
                let t = i as i64 * 40;
                let a = s.feed(t, x.map(|x| (x, 0.4, true)), SENSITIVITY[0]);
                (a != 0).then_some((t, a))
            })
            .collect()
    }
    #[test]
    fn hold_then_swipe() {
        let mut xs = vec![Some(0.5); 20];
        xs.extend([Some(0.54), Some(0.60)]);
        assert_eq!(actions(&xs), [(840, -1)])
    }
    #[test]
    fn one_dropout() {
        assert_eq!(
            actions(&[Some(0.5), Some(0.46), None, Some(0.39)]),
            [(120, 1)]
        );
        assert!(actions(&[Some(0.5), Some(0.46), None, None, Some(0.39)]).is_empty())
    }
    #[test]
    fn release_and_repeat() {
        assert_eq!(
            actions(&[
                Some(0.5),
                Some(0.46),
                Some(0.39),
                None,
                None,
                None,
                None,
                None,
                Some(0.5),
                Some(0.46),
                Some(0.39)
            ]),
            [(80, 1), (400, 1)]
        )
    }
    #[test]
    fn no_single_jump_or_drift() {
        assert!(actions(&[Some(0.3), Some(0.3), Some(0.46), Some(0.46)]).is_empty());
        assert!(actions(
            &(0..80)
                .map(|i| Some(0.2 + i as f32 * 0.005))
                .collect::<Vec<_>>()
        )
        .is_empty())
    }
}
