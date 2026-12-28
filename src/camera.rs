//! The renderer and the listener use the same viewpoint, including look-back.
use crate::{
    sim::Motion,
    track::{Frame, Track},
};
use glam::{Vec3, vec3};

pub fn eye_and_aim(
    t: &Track,
    f: Frame,
    car: Motion,
    cam: usize,
    rear: bool,
    wide: bool,
) -> (Vec3, Vec3) {
    view(t, f, car, cam, rear, wide, false)
}

pub fn view(
    t: &Track,
    f: Frame,
    car: Motion,
    cam: usize,
    rear: bool,
    wide: bool,
    steady: bool,
) -> (Vec3, Vec3) {
    let flip = if rear { -1. } else { 1. };
    let focus = f.at(car.x, 0.5);
    let q = f.q.lerp(
        car.q,
        if steady {
            0.16
        } else if cam == 1 {
            0.85
        } else {
            0.52
        },
    );
    let dir = q * Vec3::Z * flip;
    if cam == 1 || rear {
        let p = if steady {
            focus + f.q * vec3(-0.32, 0.62, 0.34 * flip)
        } else {
            car.p + car.q * vec3(-0.32, 0.62, 0.34 * flip)
        };
        (p, p + dir * 20. - Vec3::Y * 0.65)
    } else if cam == 4 {
        // Cover plate, clear of the hood and looking through the bend.
        (f.at(-1.3, 1.78), t.frame(car.s + 27.).at(0., 0.87))
    } else if cam == 5 {
        (f.at(5., 1.26) + f.dir() * 5.35, focus)
    } else if cam == 2 {
        (
            focus - f.dir() * 10. + Vec3::Y * if t.tunnel(car.s) { 4.8 } else { 6.9 },
            focus + dir * 10.,
        )
    } else if cam == 3 {
        let roadside = t.frame(car.s + 32. - car.s.rem_euclid(58.));
        (roadside.at(7., 2.1), car.p)
    } else if wide {
        (focus - dir * 8.3 + Vec3::Y * 2.52, focus + dir * 7.5)
    } else {
        (
            focus - dir * 6.65 + Vec3::Y * 2.36,
            focus + dir * 9. + Vec3::Y * 0.08,
        )
    }
}
