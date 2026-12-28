//! New York-New York (1997): Manhattan's towers at a third of their size, joined into one hotel
//! behind the harbour, with a roller coaster round them
//! (<https://en.wikipedia.org/wiki/New_York-New_York_Hotel_and_Casino>).
//!
//! The towers stand on their mapped outlines. The Empire State's height is the mapped one; the
//! others' are set by eye beside it. The Statue of Liberty is an entry of its own.
use super::plans::{Plan, Windows};
use super::*;

const LIME: Colour = [214, 204, 184];
const GREY: Colour = [156, 162, 166];
const RUST: Colour = [168, 104, 78];
const TAN: Colour = [202, 170, 128];
const GREEN: Colour = [110, 156, 140];
const TRACK: Colour = [196, 44, 40];
const TRESTLE: Colour = [214, 196, 160];
const TIMBER: Colour = [128, 96, 66];
const HARBOUR: Colour = [32, 88, 104];
const WINDOWS: Windows = Windows {
    pane: [74, 82, 90],
    storey: 3.3,
    bay: 3.4,
    share: [0.44, 0.58],
};

fn middle(ring: &[Vec2]) -> Vec2 {
    ring.iter().sum::<Vec2>() / ring.len() as f32
}

/// `ring` drawn in towards its middle.
fn drawn_in(ring: &[Vec2], share: f32) -> Vec<Vec2> {
    let mid = middle(ring);
    ring.iter().map(|p| mid + (*p - mid) * share).collect()
}

/// A tower in stages: `(share of the outline, top)`.
fn stages(s: &mut Site, c: Colour, ring: &[Vec2], steps: &[(f32, f32)]) {
    let mut lo = 0.;
    for &(share, hi) in steps {
        let ring = drawn_in(ring, share);
        s.tower_on(c, &ring, [lo, hi], WINDOWS);
        if s.near() {
            s.band_on(PALE, &ring, [hi - 0.7, hi + 0.5], 0.4);
        }
        lo = hi;
    }
}

fn towers(s: &mut Site, plan: &Plan) {
    let empire = plan.ring("empire");
    stages(
        s,
        LIME,
        &empire,
        &[(1., 88.), (0.84, 112.), (0.66, 131.), (0.46, 139.)],
    );
    let m = middle(&empire);
    s.turn(
        METAL,
        [m.x, m.y],
        &[
            (4.4, 139.),
            (3.4, 147.),
            (1., 150.),
            (0.5, 151.),
            (0., 161.),
        ],
    );
    let chrysler = plan.ring("chrysler");
    stages(s, GREY, &chrysler, &[(1., 78.), (0.8, 104.), (0.62, 116.)]);
    let m = middle(&chrysler);
    // The crown of steel arches, each inside the one below.
    let crown = [
        (8.4, 116.),
        (8., 120.),
        (6.2, 125.),
        (4.2, 130.),
        (2.2, 135.),
        (0.6, 139.),
        (0., 149.),
    ];
    s.turn(METAL, [m.x, m.y], &crown);
    if s.full() {
        for i in 0..8 {
            for (r, y) in [(7.9, 119.), (6.2, 124.), (4.3, 129.)] {
                let p = m + radial(i, 8) * r;
                s.block(DARK, [p.x, p.y, 1.1, 1.1], y, y + 2.2);
            }
        }
    }
    stages(
        s,
        RUST,
        &plan.ring("a"),
        &[(1., 92.), (0.8, 108.), (0.55, 118.)],
    );
    stages(s, TAN, &plan.ring("b"), &[(1., 100.), (0.74, 118.)]);
    let m = middle(&plan.ring("b"));
    s.taper(GREEN, [m.x, m.y, 16., 16.], 118., 130., [1., 1.]);
    stages(s, LIME, &plan.ring("c"), &[(1., 96.), (0.72, 104.)]);
    stages(s, RUST, &plan.ring("d"), &[(1., 84.)]);
    let m = middle(&plan.ring("d"));
    s.turn(TIMBER, [m.x, m.y], &[(3., 85.), (3., 90.), (0., 93.)]);
    stages(s, GREY, &plan.ring("e"), &[(1., 90.)]);
}

/// The coaster's way round the towers and over the roofs, `[x, height, z]`.
const COASTER: [[f32; 3]; 26] = [
    [20., 18., -60.],
    [-10., 34., -78.],
    [-44., 52., -80.],
    [-76., 61., -60.],
    [-92., 60., -34.],
    [-100., 38., -8.],
    [-108., 20., 22.],
    [-102., 32., 54.],
    [-76., 45., 66.],
    [-46., 30., 68.],
    [-20., 19., 66.],
    [6., 28., 60.],
    [22., 42., 40.],
    [30., 40., 14.],
    [40., 24., -8.],
    [54., 20., -34.],
    [58., 30., -62.],
    [46., 42., -86.],
    [18., 38., -98.],
    [-8., 24., -94.],
    [-6., 19., -70.],
    [16., 25., -44.],
    [44., 34., -18.],
    [54., 30., 14.],
    [44., 22., 38.],
    [30., 18., -10.],
];

/// The track at `t` of its round.
fn track(t: f32) -> Vec3 {
    let n = COASTER.len();
    let at = t.rem_euclid(1.) * n as f32;
    let (i, f) = (at as usize, at.fract());
    let p = |k: usize| Vec3::from(COASTER[(i + n + k - 1) % n]);
    let [a, b, c, d] = [p(0), p(1), p(2), p(3)];
    // Catmull-Rom.
    0.5 * (2. * b
        + (c - a) * f
        + (2. * a - 5. * b + 4. * c - d) * f * f
        + (3. * b - a - 3. * c + d) * f * f * f)
}

fn coaster(s: &mut Site) {
    let n = s.steps(260, 104, 40);
    let rail = |i: usize, side: f32| {
        let t = i as f32 / n as f32;
        let way = (track(t + 0.002) - track(t - 0.002))
            .with_y(0.)
            .normalize_or_zero();
        track(t) + Vec3::new(-way.z, 0., way.x) * side
    };
    for i in 0..n {
        if s.near() {
            for side in [-0.7, 0.7] {
                s.rod(TRACK, rail(i, side), rail(i + 1, side), 0.16);
            }
        }
        s.rod(
            TRACK,
            rail(i, 0.) - Vec3::Y * 0.7,
            rail(i + 1, 0.) - Vec3::Y * 0.7,
            0.36,
        );
    }
    if s.near() {
        let posts = s.steps(65, 52, 0);
        for i in 0..posts {
            let top = track(i as f32 / posts as f32) - Vec3::Y;
            s.rod(TRESTLE, top.with_y(12.), top, 0.4);
        }
    }
}

/// The Brooklyn Bridge along the boulevard.
fn bridge(s: &mut Site) {
    const X: f32 = 92.;
    s.block(TIMBER, [X, -10., 7., 92.], 4.2, 5.2);
    for z in [-33., 13.] {
        for x in [-3.6, 0., 3.6] {
            s.block(TAN, [X + x, z, 1.8, 3.4], 0., 14.);
        }
        s.block(TAN, [X, z, 9., 3.4], 12.4, 16.);
        s.block(TAN, [X, z, 9.6, 4.], 15.4, 16.2);
    }
    if !s.near() {
        return;
    }
    let sag = |z: f32| {
        // The main span hangs between the towers, the side spans run down to the banks.
        let u = (z + 10.) / 23.;
        if u.abs() <= 1. {
            7. + 8. * u * u
        } else {
            15. - 9. * (u.abs() - 1.)
        }
    };
    for x in [-3.2, 3.2] {
        let n = s.steps(36, 18, 0);
        for i in 0..n {
            let z = |i: usize| -56. + 92. * i as f32 / n as f32;
            let [a, b] = [i, i + 1].map(|i| Vec3::new(X + x, sag(z(i)), z(i)));
            s.rod(METAL, a, b, 0.18);
            s.rod(METAL, a.with_y(5.2), a, 0.07);
        }
    }
}

pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("new-york");
    let casino = plan.rings("casino").collect::<Vec<_>>();
    for ring in &casino {
        s.tower_on(
            TAN,
            ring,
            [0., 13.],
            Windows {
                storey: 4.4,
                bay: 4.4,
                ..WINDOWS
            },
        );
    }
    if s.near() {
        s.cornice_on(PALE, &casino, [12.4, 13.6], 0.5);
    }
    towers(s, plan);
    // Greenwich Village's houses along the boulevard.
    for i in 0..9 {
        let c = [RUST, LIME, TAN, GREEN][i * 7 % 4];
        let z = -92. + 11. * i as f32;
        s.masonry(c, [70., z, 9., 10.2], 0., 13. + (i * 5 % 4) as f32 * 2.2);
    }
    coaster(s);
    bridge(s);
    let harbour = [
        [82., 44.],
        [122., 44.],
        [122., 112.],
        [70., 112.],
        [70., 90.],
        [82., 78.],
    ];
    s.lake_on(HARBOUR, &harbour.map(Vec2::from), 0.62);
}
