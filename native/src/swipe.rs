use std::collections::VecDeque;
#[derive(Default)]
pub struct Swipe {
    path: VecDeque<(i64, f32, f32)>,
    until: i64,
}
impl Swipe {
    // Coordinates are mirrored. Positive action means next slide.
    pub fn feed(&mut self, t: i64, p: Option<(f32, f32, bool)>, threshold: f32) -> i32 {
        let Some((x, y, true)) = p else {
            self.path.clear();
            return 0;
        };
        if t < self.until {
            return 0;
        }
        if let Some(&(last, a, b)) = self.path.back() {
            if t <= last || t - last > 240 || (x - a).hypot(y - b) > 0.26 {
                self.path.clear()
            }
        }
        self.path.push_back((t, x, y));
        while self.path.front().is_some_and(|p| t - p.0 > 700) {
            self.path.pop_front();
        }
        let (start, a, b) = self.path[0];
        let dx = x - a;
        let d = dx.abs();
        if self.path.len() < 3
            || t - start < 85
            || d < threshold
            || d * 1000. < 0.25 * (t - start) as f32
            || d < 1.3 * (y - b).abs()
        {
            return 0;
        }
        let mut travel = 0.;
        let mut vertical = 0.;
        for (u, v) in self.path.iter().zip(self.path.iter().skip(1)) {
            travel += (v.1 - u.1).abs();
            vertical += (v.2 - u.2).abs()
        }
        if d < 0.72 * travel || d < vertical {
            return 0;
        }
        self.path.clear();
        self.until = t + 1000;
        if dx < 0. {
            1
        } else {
            -1
        }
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
