use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Radial {
    pub inner: f32,
    pub outer: f32,
    pub gap: f32,
    pub rotation: f32,
}
impl Default for Radial {
    fn default() -> Self {
        Self {
            inner: 82.,
            outer: 210.,
            gap: 4.,
            rotation: -std::f32::consts::FRAC_PI_2,
        }
    }
}
impl Radial {
    pub fn validate(&self) -> bool {
        self.inner.is_finite()
            && self.outer.is_finite()
            && self.gap.is_finite()
            && self.rotation.is_finite()
            && self.inner >= 35.
            && self.outer >= self.inner + 45.
            && self.outer <= 350.
            && (0. ..=12.).contains(&self.gap)
    }
    pub fn hit(&self, x: f32, y: f32, count: usize) -> Option<usize> {
        if count == 0 {
            return None;
        }
        let r = x.hypot(y);
        if r < self.inner || r > self.outer {
            return None;
        }
        let step = TAU / count as f32;
        let angle = (y.atan2(x) - self.rotation + step / 2.).rem_euclid(TAU);
        let within = angle.rem_euclid(step);
        if within < self.gap / (2. * r) || within > step - self.gap / (2. * r) {
            return None;
        }
        Some((angle / step) as usize % count)
    }
    /// Mesh strip vertices (outer/inner pairs). Avoid concave polygon filling.
    pub fn strip(&self, index: usize, count: usize, offset: f32) -> Vec<[f32; 2]> {
        let step = TAU / count as f32;
        let mid = self.rotation + index as f32 * step;
        let mut vertices = Vec::with_capacity(66);
        for s in 0..=32 {
            for r in [self.outer, self.inner] {
                let gap = self.gap / (2. * r);
                let a = mid - step / 2. + gap + (step - 2. * gap) * s as f32 / 32.;
                vertices.push([
                    r * a.cos() + offset * mid.cos(),
                    r * a.sin() + offset * mid.sin(),
                ]);
            }
        }
        vertices
    }
}
/// Clamp a logical window to a physical monitor's work area after DPI conversion.
pub fn placement(cursor: [f32; 2], work: [f32; 4], size: [f32; 2], dpi: f32) -> [f32; 2] {
    let s = dpi.max(0.5);
    [0, 1].map(|i| {
        ((cursor[i] - size[i] * s / 2.).max(work[i])).min((work[i + 2] - size[i] * s).max(work[i]))
            / s
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit_respects_hub_gaps_and_outer_edge() {
        let r = Radial::default();
        assert_eq!(r.hit(0., -140., 8), Some(0));
        assert_eq!(r.hit(0., 0., 8), None);
        assert_eq!(r.hit(0., -211., 8), None);
        let a = r.rotation + TAU / 16.;
        assert_eq!(r.hit(140. * a.cos(), 140. * a.sin(), 8), None);
        for i in 0..8 {
            let a = r.rotation + i as f32 * TAU / 8.;
            assert_eq!(r.hit(150. * a.cos(), 150. * a.sin(), 8), Some(i));
        }
    }
    #[test]
    fn monitor_dpi_and_negative_origin() {
        assert_eq!(
            placement([-100., 150.], [-1920., 0., 0., 1080.], [500., 500.], 2.),
            [-500., 0.]
        );
    }
}
