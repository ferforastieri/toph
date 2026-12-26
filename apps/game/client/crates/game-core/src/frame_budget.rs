use super::*;

/// Only the 3D pass and scenery detail adapt. Input, HUD and simulation stay independent.
#[derive(Resource, Default)]
pub struct FrameBudget {
    elapsed: f32,
    frames: u32,
    longest: f32,
    steps: u32,
}

impl FrameBudget {
    const MAX_STEPS: u32 = 5;

    pub fn constrained(&self) -> bool {
        self.steps >= 4
    }

    pub fn measure(&mut self, dt: f32, physical: UVec2, quality: Quality) -> UVec2 {
        // Ignore the longest sample in each window so a single tab suspension
        // does not lower detail. Repeated stalls still count at sub-1 FPS.
        if dt.is_finite() && dt > 0. {
            let sample = dt.min(1.);
            self.longest = self.longest.max(sample);
            self.elapsed += sample;
            self.frames += 1;
        }
        let active = self.elapsed - self.longest;
        if active >= 2. {
            let fps = (self.frames - 1) as f32 / active;
            if fps < 45. {
                let step = if fps < 15. { 2 } else { 1 };
                self.steps = (self.steps + step).min(Self::MAX_STEPS);
            } else if fps > 57. {
                self.steps = self.steps.saturating_sub(1);
            }
            self.elapsed = 0.;
            self.longest = 0.;
            self.frames = 0;
        }
        let max_pixels: f32 = match quality {
            Quality::Low => 921_600.,
            Quality::Medium => 2_073_600.,
            Quality::High => 3_686_400.,
        };
        let pixels = physical.as_vec2();
        let scale =
            (max_pixels / (pixels.x * pixels.y)).sqrt().min(1.) * (1. - self.steps as f32 * 0.1);
        (pixels * scale).round().as_uvec2().max(UVec2::ONE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_alone_does_not_shrink_the_view() {
        let mut budget = FrameBudget::default();
        let size = UVec2::new(1280, 720);
        assert_eq!(budget.measure(60., size, Quality::Medium), size);
        for _ in 0..180 {
            assert_eq!(budget.measure(1. / 60., size, Quality::Medium), size);
        }
    }

    #[test]
    fn sustained_stalls_reduce_work_then_recover() {
        let mut budget = FrameBudget::default();
        let size = UVec2::new(1280, 720);
        for _ in 0..12 {
            budget.measure(1.4, size, Quality::Medium);
        }
        assert!(budget.constrained());
        assert_eq!(budget.measure(0., size, Quality::Medium), size / 2);
        for _ in 0..800 {
            budget.measure(1. / 72., size, Quality::Medium);
        }
        assert!(!budget.constrained());
        assert_eq!(budget.measure(0., size, Quality::Medium), size);
    }
}
