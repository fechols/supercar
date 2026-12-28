//! Shadow coverage in the same orthographic space used by the depth passes.
use glam::camera::lh::{proj::directx::orthographic, view::look_at_mat4};
use glam::{Mat4, Vec3, vec3};

pub const NEAR: u8 = 1;
pub const FAR: u8 = 2;

#[derive(Default, Clone, Copy)]
pub struct Bounds {
    center: Vec3,
    half: Vec3,
}

impl Bounds {
    pub fn from_points(points: impl Iterator<Item = Vec3>) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = -min;
        for p in points {
            min = min.min(p);
            max = max.max(p);
        }
        Self {
            center: (min + max) * 0.5,
            half: (max - min) * 0.5,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Cascades {
    pub sun: Mat4,
    pub wide: [f32; 4],
}

impl Cascades {
    pub fn new(focus: Vec3, size: (u32, u32), far: Option<(Vec3, u32)>) -> Self {
        Self::oriented(vec3(0.88, 1., -0.48), focus, size, far)
    }
    pub fn oriented(
        sun_dir: Vec3,
        focus: Vec3,
        size: (u32, u32),
        far: Option<(Vec3, u32)>,
    ) -> Self {
        let (w, h) = size;
        let span = 52.;
        let tall = span * h as f32 / w as f32;
        let rotation = look_at_mat4(Vec3::ZERO, -sun_dir, Vec3::Y);
        // Snap each map independently but share the light direction and depth interval.
        let snap = |p, pitch: f32| (rotation.transform_point3(p) / pitch).round() * pitch;
        let center = snap(focus, span / w as f32);
        let sun = orthographic(-span * 0.5, span * 0.5, -tall * 0.5, tall * 0.5, 0., 380.)
            * Mat4::from_translation(Vec3::Z * 190. - center)
            * rotation;
        let wide = if let Some((ahead, resolution)) = far {
            let width = 156.;
            let offset = center - snap(ahead, width / resolution as f32);
            [
                span / width,
                tall / width,
                2. * offset.x / width,
                2. * offset.y / width,
            ]
        } else {
            [0., 0., 4., 4.]
        };
        Self { sun, wide }
    }

    // A prop can extend into the blend long before its pivot reaches the map.
    // Project the entire box, including rotation and scale. The absolute basis
    // gives the extents of all eight corners without transforming each one.
    pub fn coverage(&self, model: Mat4, bounds: Bounds) -> u8 {
        let light = self.sun * model;
        let center = light.transform_point3(bounds.center);
        let half = light.x_axis.truncate().abs() * bounds.half.x
            + light.y_axis.truncate().abs() * bounds.half.y
            + light.z_axis.truncate().abs() * bounds.half.z;
        // The shader finishes its fades at 0.98 in clip space. Retain the
        // full map here, leaving room for the hardware comparison footprint.
        let [sx, sy, tx, ty] = self.wide;
        let near = center.x.abs() <= 1. + half.x && center.y.abs() <= 1. + half.y;
        let far = (center.x * sx + tx).abs() <= 1. + half.x * sx
            && (center.y * sy + ty).abs() <= 1. + half.y * sy;
        (if near { NEAR } else { 0 }) | (if far { FAR } else { 0 })
    }
}
