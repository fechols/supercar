//! Typeset spreads for the 1995 Annual. Driving and photography use the
//! same splines, sun directions, scenery and model streams.
use super::*;
use crate::roadsides;

const STOCK: u32 = 0xeee8d9;
const WEATHER: [&str; 7] = [
    "MORNING HAZE",
    "MARINE LAYER",
    "DRY HEAT",
    "DUSK",
    "HIGH OVERCAST",
    "CLEAR",
    "MOONLIGHT",
];

/// Flush in reading order so text always comes back from the font page.
pub(super) fn photo(b: &mut Batch, begin: &mut usize, n: usize, rect: [f32; 4]) {
    b.overlay(*begin);
    let start = b.ui.len();
    b.sheet = PageTexture::Annual;
    let ratio = rect[2] / rect[3];
    let w = (496. * ratio).min(1008.);
    let h = (1008. / ratio).min(496.);
    b.sprite(
        rect,
        [
            (n % 2 * 1024 + 512) as f32 - w * 0.5,
            (n / 2 * 512 + 256) as f32 - h * 0.5,
            w,
            h,
        ],
        0xffffff,
    );
    b.overlay(start);
    b.sheet = PageTexture::Base;
    *begin = b.ui.len();
}

pub(super) fn masthead(b: &mut Batch, cover: bool) {
    b.rect(0., 0., 1280., 720., STOCK);
    b.rect(0., 0., 1280., 10., RED);
    b.logo(31., 24., 658., INK);
    b.rect(703., 35., 6., 85., RED);
    b.text(730., 40., DISPLAY, 34., INK, "ROAD TEST ANNUAL");
    b.text(
        732.,
        94.,
        MONO,
        18.,
        0x435255,
        if cover {
            "COVER STORY    /    SIX TESTS"
        } else {
            "AMERICAN WEST     /     VOL. 01"
        },
    );
    b.rect(1088., 33., 155., 88., RED);
    b.center(1165., 51., DISPLAY, 51., STOCK, "1995");
    b.rect(36., 145., 1208., 3., INK);
    b.rect(36., 164., 425., 477., INK);
    b.rect(36., 164., 425., 5., RED);
    b.text(
        55.,
        182.,
        MONO,
        17.,
        MIST,
        if cover { "DRIVER'S LOG" } else { "CONTENTS" },
    );
    b.right(
        441.,
        182.,
        MONO,
        17.,
        GOLD,
        if cover { "06 TESTS" } else { "SELECT / CHANGE" },
    );
}

fn profile(b: &mut Batch, t: &Track, x: f32, y: f32, w: f32, h: f32) {
    let (low, high) = t
        .samples
        .iter()
        .map(|s| s.p.y)
        .fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let p = |i: i32| {
        let u = i as f32 / 80.;
        [
            x + w * u,
            y + h * (high - t.frame(u * t.len).p.y) / (high - low).max(0.1),
        ]
    };
    for i in 0..80 {
        let (a, c) = (p(i), p(i + 1));
        b.quad([a, c, [c[0], y + h], [a[0], y + h]], 0xa65c40, 0x59483a);
        b.line(a[0], a[1], c[0], c[1], 1.8, GOLD);
    }
    b.rect(x, y + h, w, 1., MIST);
}

pub(super) fn spread(
    g: &Session,
    b: &mut Batch,
    scene: &Scene,
    begin: &mut usize,
    cover: bool,
    id: usize,
) {
    let size = b.body();
    let p = &g.profile;
    let cfg = p.setup;
    let course = cfg.course;
    let track = &g.preview;
    let route = !cover && (g.row == 3 || cfg.mode == 3);
    masthead(b, cover);
    photo(b, begin, course, [480., 164., 764., 354.]);
    if route {
        b.rect(480., 164., 764., 40., 0xce0c151b);
        b.text(
            498.,
            174.,
            MONO,
            18.,
            PAPER,
            &format!("ROAD BOOK    /    0{}     {}", course + 1, REGIONS[course]),
        );
        b.right(1226., 174., MONO, 18., GOLD, WEATHER[course]);
        b.rect(977., 397., 251., 106., 0xdd10191f);
        map(b, track, 992., 409., 218., 44., &[], false);
        profile(b, track, 991., 464., 220., 27.);
        b.text(481., 537., DISPLAY, 37., INK, &NAMES[course].to_uppercase());
        b.right(1241., 538., MONO, 21., INK, &b.access.distance(track.len));
        b.rect(482., 583., 762., 1., 0x8c8b80);
        b.fit(
            483.,
            587.,
            760.,
            BOLD,
            size - 1.,
            INK,
            &format!(
                "{}    /    {}    /    {}",
                roadsides::name(course * 3),
                roadsides::name(course * 3 + 1),
                roadsides::name(course * 3 + 2)
            ),
        );
        let r = &p.records[p.key()];
        let note = if cfg.mode == 3 {
            format!(
                "{}  /  {}",
                if p.wins & (1 << course) > 0 {
                    "PASS"
                } else {
                    "OPEN"
                },
                objective(course, b.access.metric)
            )
        } else if r.time > 0. {
            format!(
                "PERSONAL BEST   {}   /   {:.0} {}",
                stamp(r.time),
                b.access.speed(r.top),
                b.access.unit()
            )
        } else {
            "NO TIME TRIAL RECORD".into()
        };
        b.fit(483., 615., 760., BOLD, size, 0x77301d, &note);
    } else {
        b.grad(480., 320., 764., 198., 0x01111a23, 0x93121d24);
        b.rect(480., 164., 168., 29., RED);
        b.center(
            564.,
            170.,
            BOLD,
            15.,
            PAPER,
            if cover { "COVER CAR" } else { "ON TEST" },
        );
        b.overlay(*begin);
        scene.studio(
            b,
            id,
            if cover { 0.91 } else { g.spin },
            [517, 174, 694, 354],
        );
        *begin = b.ui.len();
        b.rect(480., 490., 764., 28., 0xe9121b21);
        b.text(
            496.,
            493.,
            MONO,
            size.min(21.),
            PAPER,
            &format!("0{}   /   {}", course + 1, NAMES[course].to_uppercase()),
        );
        b.right(
            1229.,
            493.,
            MONO,
            size.min(21.),
            GOLD,
            &format!("{}    {}", WEATHER[course], b.access.distance(track.len)),
        );
        b.fit(
            481.,
            536.,
            561.,
            DISPLAY,
            49.,
            INK,
            &CARS[id].to_uppercase(),
        );
        b.right(1242., 540., DISPLAY, 40., RED, &format!("{} HP", HP[id]));
        b.rect(483., 599., 760., 1., 0x8d8981);
        b.fit(
            484.,
            608.,
            601.,
            MONO,
            size.min(24.),
            INK,
            &format!(
                "0{}   /   {}    /    {}",
                id + 1,
                CLASS[class(id)],
                ENGINE[id]
            ),
        );
        b.right(
            1242.,
            608.,
            MONO,
            size.min(24.),
            INK,
            &format!("{:.0} {}", b.access.speed(TOP[id] as f32), b.access.unit()),
        );
    }
}

pub(super) fn showroom(b: &mut Batch, begin: &mut usize, id: usize) {
    b.rect(537., 132., 701., 421., STOCK);
    b.grad(544., 139., 687., 284., 0x869093, 0xf6f0dc);
    b.grad(544., 423., 687., 123., 0xd4cebd, 0x8f8d83);
    b.text(560., 155., MONO, 18., INK, "SC   /   STUDIO");
    b.right(1210., 155., MONO, 18., INK, &format!("TEST 0{}", id + 1));
    b.overlay(*begin);
    *begin = b.ui.len();
}
