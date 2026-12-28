use game::{
    race::{Race, Setup},
    roadsides as art,
    track::Track,
    trails::Trails,
};
use std::collections::HashSet;

#[test]
fn route_art_matches_simulation_stations() {
    let mut names = HashSet::new();
    for i in 0..7 {
        let road = Track::new(i);
        let sites = art::SITES[i];
        println!("{} m    {} sites", road.len, sites.len());
        for n in 0..3 {
            let a = 3 * i + n;
            assert!(names.insert(art::name(a)));
            let s = road.len * (n as f32 + 0.5) / 3.;
            assert_eq!(art::stretch(&road, s).0, a);
            assert!(
                sites
                    .iter()
                    .any(|&(_, d, ..)| art::stretch(&road, d).0 == a)
            );
            assert!(art::name(a).is_ascii() && !art::name(a).is_empty());
        }
        if road.circuit {
            assert_eq!(art::stretch(&road, road.len), (i * 3, 0.));
            assert_eq!(art::stretch(&road, -10.).0, i * 3 + 2);
        }
        for &(model, s, x, k, q) in sites {
            assert!((12..62).contains(&model));
            assert!(k > 0. && q.is_finite() && x.abs() >= 10.);
            assert!(
                s > 0. && s < road.len && !road.tunnel(s) && !road.bridge(s),
                "course {i} station {s} model {model} cannot be placed by the road"
            );
        }
        for j in 0..=(road.len / 5.) as i32 {
            let s = j as f32 * 5.;
            for side in [-1., 1.] {
                let h = art::heights(&road, s, side, art::lot(&road, s, side));
                for (d, y) in [8.6, 14., 24., 48.].into_iter().zip(h) {
                    assert!((art::elevation(h, d) - y).abs() < 1e-4);
                }
            }
        }
    }
    assert_eq!(names.len(), 21);
}
#[test]
fn wheel_marks_fade_and_do_not_connect_after_recovery() {
    let mut r = Race::new(Setup {
        split: true,
        ..Setup::default()
    });
    let mut history = Trails::default();
    for (i, car) in r.drivers.iter_mut().enumerate() {
        car.ground = 4;
        car.m.v = 50.;
        car.slip = 0.75;
        car.m.x = if i == 0 { 0. } else { 7.96 };
    }
    for j in 0..450 {
        r.tick = j * 3;
        for car in &mut r.drivers {
            car.m.s += 1.;
            let f = r.road.frame(car.m.s);
            car.m.p = f.at(car.m.x, 0.52);
            car.m.q = f.q;
        }
        history.tick(&r);
    }
    assert_eq!(history.rubber.len(), 420);
    assert!(history.clouds.len() <= 64);
    assert!(history.clouds.iter().any(|v| v.dust));
    assert!(history.clouds.iter().any(|v| !v.dust));
    r.tick += 3;
    r.drivers[0].m.s += 30.;
    r.drivers[0].m.p = r.road.frame(r.drivers[0].m.s).at(0., 0.52);
    history.tick(&r);
    assert!(history.rubber.iter().all(|v| v.a.distance(v.b) < 2.));
    for car in &mut r.drivers {
        car.ground = 0;
    }
    r.tick += 120 * 2;
    history.tick(&r);
    assert!(history.clouds.is_empty() && !history.rubber.is_empty());
    r.tick += 120 * 18;
    history.tick(&r);
    assert!(history.rubber.is_empty());
}

fn count(data: &mut &[u8]) -> usize {
    let (a, b) = data.split_at(4);
    *data = b;
    u32::from_le_bytes(a.try_into().unwrap()) as usize
}
fn mesh(data: &mut &[u8]) -> usize {
    let n = count(data);
    assert!(n > 0 && n % 3 == 0);
    let (vertices, rest) = data.split_at(n * 24);
    for v in vertices.chunks_exact(24) {
        for p in v[..20].chunks_exact(4) {
            assert!(f32::from_le_bytes(p.try_into().unwrap()).is_finite());
        }
        for uv in v[12..20].chunks_exact(4) {
            assert!((0.0..=1.0).contains(&f32::from_le_bytes(uv.try_into().unwrap())));
        }
    }
    *data = rest;
    n
}
#[test]
fn all_models_have_three_lods_and_each_cabin_has_a_wheel() {
    let garage = std::fs::read("game/garage.bin").unwrap();
    let mut data = garage.strip_prefix(b"SCM2").unwrap();
    assert_eq!(count(&mut data), 62);
    for i in 0..62 {
        data = &data[12..];
        assert_eq!(count(&mut data), usize::from(i >= 12));
        assert!(count(&mut data) <= 3);
        let (near, mid, far) = (mesh(&mut data), mesh(&mut data), mesh(&mut data));
        assert!(near >= mid && mid >= far, "{i}: {near}/{mid}/{far}");
    }
    assert!(data.is_empty());
    let cabins = std::fs::read("game/cabins.bin").unwrap();
    data = cabins.strip_prefix(b"CAB1").unwrap();
    for _ in 0..8 {
        data = &data[20..];
        mesh(&mut data);
        mesh(&mut data);
    }
    assert!(data.is_empty());
}

// Project actual cooked vertices into the curved road. A plausible lateral
// offset at the pivot can still put a corner of a large building in a lane.
#[test]
fn landmarks_leave_the_driving_surface_clear() {
    let garage = std::fs::read("game/garage.bin").unwrap();
    let mut data = &garage[8..];
    let mut meshes = Vec::new();
    for _ in 0..62 {
        data = &data[20..];
        let block = data;
        for _ in 0..3 {
            mesh(&mut data);
        }
        meshes.push(&block[..block.len() - data.len()]);
    }
    let mut intrusions = vec![];
    for i in 0..7 {
        let t = Track::new(i);
        for &(id, s, x, scale, yaw) in art::SITES[i] {
            let (height, angle) = art::mounting(id, x, yaw);
            let f = t.frame(s);
            let pos = f.at(x, height);
            let q = glam::Quat::from_rotation_y(angle + f.dir().x.atan2(f.dir().z));
            let mut data = meshes[id];
            let mut clearance = f32::INFINITY;
            for _ in 0..3 {
                let n = count(&mut data);
                for v in data[..n * 24].chunks_exact(24) {
                    let val = |i: usize| f32::from_le_bytes(v[i..i + 4].try_into().unwrap());
                    let p = pos + q * glam::vec3(val(0), val(4), val(8)) * scale;
                    let g = t.frame(t.locate(p, s));
                    let h = g.up().dot(p - g.p);
                    if (-0.5..4.).contains(&h) {
                        clearance = clearance.min(g.right().dot(p - g.p).abs());
                    }
                }
                data = &data[n * 24..];
            }
            if clearance < game::track::HALF + 0.5 {
                intrusions.push((i, id, s, clearance));
            }
        }
    }
    assert!(intrusions.is_empty(), "Landmarks in a lane {intrusions:?}");
}
