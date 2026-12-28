//! Caesars Palace (1966, its towers of 1979 to 2012): white Roman towers round a forecourt, with
//! the round Colosseum theatre of 2003 (<https://en.wikipedia.org/wiki/Caesars_Palace>).
use super::plans::{Plan, Windows, walls};
use super::*;

const MARBLE: Colour = [236, 230, 218];
const POOL: Colour = [36, 128, 150];
const SHADE: Colour = [66, 60, 56];
const WINDOWS: Windows = Windows {
    pane: [92, 100, 108],
    storey: 3.5,
    bay: 4.2,
    share: [0.56, 0.52],
};

/// A tower on a mapped outline with giant pilasters between its windows, an entablature and, on
/// its two longest walls, a pediment.
fn roman(s: &mut Site, ring: &[Vec2], top: f32) {
    let eaves = top - 9.;
    s.tower_on(MARBLE, ring, [12., eaves], WINDOWS);
    if !s.near() {
        s.raised(WHITE, ring, [eaves, top]);
        return;
    }
    s.raised(WHITE, ring, [eaves, eaves + 5.]);
    s.band_on(WHITE, ring, [eaves - 0.8, eaves + 0.6], 1.2);
    s.band_on(WHITE, ring, [eaves + 3.8, eaves + 5.], 1.6);
    let long: Vec<_> = walls(ring).filter(|w| w.2 > 35.).collect();
    for (a, along, len) in long {
        let out = Vec2::new(-along.y, along.x);
        let mid = a + along * len * 0.5;
        let wall = Wall::new(mid.into(), out.into(), s.lod);
        let n = (len / 12.6).round() as usize;
        for i in 0..=n {
            let u = (len - 1.8) * (i as f32 / n as f32 - 0.5);
            wall.rib(s.m.part(WHITE), [u - 0.8, u + 0.8], [12., eaves - 0.8], 0.8);
        }
        let w = (0.45 * len).min(46.);
        wall.gable(s.m.part(WHITE), [0., w], [eaves + 5., 0.09 * w], 1.4);
    }
}

/// The Colosseum theatre: a drum in arcades.
fn colosseum(s: &mut Site) {
    let theatre = [108., 14.];
    s.turn(
        MARBLE,
        theatre,
        &[(30., 0.), (30., 26.), (31.4, 26.4), (31.4, 28.), (29., 28.)],
    );
    if s.near() {
        let n = 28;
        for i in 0..n {
            let d = radial(i, n);
            let at = Vec2::from(theatre) + d * 30.;
            let wall = Wall::new(at.into(), d.into(), s.lod);
            for (lo, hi) in [(1., 8.), (10., 16.4), (18., 24.)] {
                let o = Opening::new(0., 3.6, lo, hi, Head::Round);
                s.window([SHADE, WHITE], wall, o);
            }
            let q = Vec2::from(theatre) + radial(2 * i + 1, 2 * n) * 30.3;
            s.rod(WHITE, point(q, 0.), point(q, 26.), 0.5);
        }
        for y in [8.8, 17.] {
            s.turn(WHITE, theatre, &[(30.7, y), (30.7, y + 0.8)]);
        }
    }
}

/// The hotel. As `founded` it has yet to get its towers of 1998 to 2012 and the Colosseum.
pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("caesars");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.raised(MARBLE, ring, [0., 12.]);
    }
    if s.near() {
        s.cornice_on(WHITE, &podium, [10.8, 12.8], 0.8);
    }
    if s.phase != Some("founded") {
        for (name, top) in [("palace", 133.), ("augustus", 111.), ("octavius", 107.)] {
            roman(s, &plan.ring(name), top);
        }
        colosseum(s);
    }
    for (name, top) in [
        ("forum", 71.),
        ("julius", 52.),
        ("annex", 45.),
        ("nobu", 40.),
    ] {
        let ring = plan.ring(name);
        s.tower_on(MARBLE, &ring, [0., top - 3.], WINDOWS);
        s.raised(WHITE, &ring, [top - 3., top]);
        if s.near() {
            s.band_on(WHITE, &ring, [top - 3.4, top - 2.4], 0.9);
        }
    }
    // The temple front over the doors and the long pool with its fountains before it.
    s.portico(WHITE, [70., 62., 34., 16.], 0., 20.);
    let pool = [[96., 66.], [170., 66.], [170., 78.], [96., 78.]].map(Vec2::from);
    s.lake_on(POOL, &pool, 0.62);
    if s.near() {
        use timefly_landmarks_kit::fountains::{Nozzle, row};
        let jets = row(Nozzle::Oarsman, 14, false, |t| {
            Vec3::new(100. + 66. * t, 0.62, 72.)
        });
        s.m.jets.extend(jets);
        // Winged Victory at the head of the pool.
        s.block(MARBLE, [90., 72., 5., 5.], 0., 3.);
        s.statue(WHITE, [90., 72., 3., 3.], 3., 9.);
    }
}
