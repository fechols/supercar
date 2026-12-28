use game::{
    shadow::{Bounds, Cascades, FAR, NEAR},
    track::Track,
};
use glam::{Mat4, Quat, Vec3, vec3};

#[test]
fn rotated_bounds_cover_each_cascade_even_when_the_pivot_is_outside() {
    let light = Cascades {
        sun: Mat4::IDENTITY,
        wide: [0.25, 0.25, -0.125, 0.25],
    };
    // Local Z becomes light-space X. The pivot is at the base of the mesh.
    let bounds = Bounds::from_points([vec3(-0.1, 0., -1.), vec3(0.1, 1., 1.)].into_iter());
    let at = |x| {
        Mat4::from_scale_rotation_translation(
            Vec3::splat(0.5),
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            vec3(x, -1.4, 0.),
        )
    };
    assert_eq!(light.coverage(at(1.45), bounds), NEAR | FAR);
    assert_eq!(light.coverage(at(1.55), bounds), FAR);
    assert_eq!(light.coverage(at(4.95), bounds), FAR);
    assert_eq!(light.coverage(at(5.05), bounds), 0);
}

#[test]
fn furnace_creek_spire_stays_in_both_maps_across_the_old_cutoff() {
    let road = Track::new(3);
    // Both drivers pass the left spire at 1780 m during the first lap.
    let r = 0.14;
    let base = road.frame(1780.).at(-17. - r * 16., -1.8);
    let model = Mat4::from_scale_rotation_translation(
        Vec3::splat(0.19 + r * 0.74),
        Quat::from_rotation_y(r * 5.),
        base,
    );
    let bounds =
        Bounds::from_points([vec3(-15.4, -0.8, -15.4), vec3(15.6, 36.8, 14.4)].into_iter());
    for x in [-4.27, -0.94] {
        let mut crossed = [false; 2];
        for i in 0..=30 {
            let s = 1735. + 0.5 * i as f32;
            let f = road.frame(s);
            let focus = f.at(x, 0.5);
            let eye = focus - f.dir() * 8.3 + Vec3::Y * 2.52;
            crossed[(base.distance(eye) < 50.) as usize] = true;
            let ahead = road.frame(s + 46.).at(0., 0.5);
            for size in [(512, 512), (1024, 1204)] {
                for far in [None, Some((ahead, 256)), Some((ahead, 512))] {
                    let light = Cascades::new(focus + f.dir() * 11., size, far);
                    let expected = if far.is_some() { NEAR | FAR } else { NEAR };
                    assert_eq!(light.coverage(model, bounds), expected, "s={s} x={x}");
                }
            }
        }
        assert!(crossed.into_iter().all(|side| side));
    }
}
