//! The castle hill of Quedlinburg, where the first king of the Germans lies buried and noble ladies ruled
//! a town of their own for nine hundred years: a church of 1129 on the rock, with their palace round it.
//! `+x` is the altar.
use super::*;

const STONE: Colour = [204, 178, 134];
const ROCK: Colour = [168, 148, 114];
const LOOK: Look = Look {
    stone: STONE,
    inside: [222, 204, 170],
    roof: TILES,
    pane: PANE,
    glass: CLEAR,
    pointed: false,
    pictures: false,
};
const AXIS: f32 = 10.5;
const CHURCH: Church = Church {
    look: LOOK,
    west: -22.,
    bay: 4.8,
    bays: 6,
    cross: 9.4,
    arm: 13.4,
    wing: 0.,
    choir: 2,
    nave: 5.,
    side: 10.2,
    chevet: 5.,
    arcade: 6.4,
    aisle: 7.4,
    sill: 11.4,
    wall: 15.4,
    vault: 15.6,
    ridge: 21.6,
    facets: 0,
    chapel: 0.,
    flying: 0,
    gallery: false,
    outer: None,
};

pub(super) fn hill(s: &mut Site) {
    let phase = s.phase;
    rock(s);
    s.with_finish(Finish::Stone, |s| {
        s.placed(Vec2::new(0., AXIS), 0., |s| {
            CHURCH.build(s);
            choir(s, phase != Some("ottonian"));
            front(s, phase);
        });
    });
    palace(s, phase == Some("ottonian"));
}

/// The top of the hill, with a wall round its edge.
fn rock(s: &mut Site) {
    let rim = [
        Vec2::new(-66., -20.),
        Vec2::new(-52., -37.),
        Vec2::new(-10., -38.),
        Vec2::new(24., -30.),
        Vec2::new(52., -14.),
        Vec2::new(64., 6.),
        Vec2::new(52., 28.),
        Vec2::new(10., 34.),
        Vec2::new(-40., 33.),
        Vec2::new(-66., 24.),
    ];
    s.polygon(TURF, &rim, 0., LOW);
    for i in 0..rim.len() {
        let [a, b] = [rim[i], rim[(i + 1) % rim.len()]];
        s.strip(ROCK, [a, b], [-7., 1.8], 1.);
        if s.near() {
            s.post(ROCK, a, &[(1.4, -7.), (1.1, 1.9)], 6);
        }
    }
    for i in 0..6 {
        let p = Vec2::new(34. + 2.6 * i as f32, 18. - 6. * i as f32);
        tree(s, p, 6. + (i % 3) as f32, i);
    }
}

fn choir(s: &mut Site, gothic: bool) {
    let e = CHURCH.stops()[2];
    if gothic {
        // The high choir of 1320 has tall pointed windows.
        let p = Vec2::new(e, 0.);
        s.post(STONE, p, &[(5.8, 0.), (5.8, 17.)], 8);
        s.steep(TILES, p, [6.4, 17., 24.], 8);
        for k in [-1., 0., 1.] {
            let v = Vec2::from_angle(0.25 * PI * k);
            // The flat sides lie between the corners.
            let v = Vec2::from_angle(v.to_angle() + 0.125 * PI);
            s.light(PANE, point(p + v * 5.4, 6.4), v, [2.2, 8.6], true);
        }
    } else {
        s.apse_end(e);
    }
    for side in [-1., 1.] {
        let p = Vec2::new(CHURCH.stops()[1], side * 9.);
        s.post(STONE, p, &[(3.2, 0.), (3.2, 7.4)], s.steps(14, 10, 6));
        s.post(TILES, p, &[(3.6, 7.4), (0., 10.4)], s.steps(14, 10, 6));
        // A band of carved beasts and vines runs under the eaves.
        let z = side * (CHURCH.nave + 0.7);
        s.block(
            [226, 204, 160],
            [CHURCH.west + 14.4, z, 28.8, 0.3],
            CHURCH.wall - 1.2,
            CHURCH.wall - 0.6,
        );
    }
}

impl Site<'_> {
    fn apse_end(&mut self, x: f32) {
        let p = Vec2::new(x, 0.);
        let n = self.steps(18, 12, 6);
        self.post(STONE, p, &[(4.6, 0.), (4.6, 11.)], n);
        self.post(TILES, p, &[(5.1, 11.), (0., 15.)], n);
        for a in [-0.8_f32, 0., 0.8] {
            let v = Vec2::from_angle(a);
            self.light(PANE, point(p + v * 4.6, 5.), v, [1., 2.6], false);
        }
    }
}

/// The west front. It had one finished tower at most until 1882, then two with tall folded points, and
/// since 1948 two with low caps, because shells hit the points in April 1945.
fn front(s: &mut Site, phase: Option<&str>) {
    let x = CHURCH.west - 4.4;
    s.block(STONE, [x, 0., 8., 10.6], 0., 21.);
    s.ridged(TILES, [x, 0., 8.4, 11.2], 21., 4.4);
    s.light(
        DARK,
        Vec3::new(x - 4., LOW, 0.),
        Vec2::NEG_X,
        [3., 5.],
        false,
    );
    for z in [-2.6, 0., 2.6] {
        s.light(
            PANE,
            Vec3::new(x - 4., 13., z),
            Vec2::NEG_X,
            [1.2, 3.],
            false,
        );
    }
    for side in [-1., 1.] {
        let p = Vec2::new(x, side * 8.6);
        let half = 4.;
        let old = matches!(phase, Some("ottonian" | "gothic"));
        let top = match (old, side > 0.) {
            (true, true) => 15.,
            (true, false) => 27.,
            _ => 32.,
        };
        s.block(STONE, [p.x, p.y, 8., 8.], 0., top);
        for y in [8.6, 15., 21., 27.] {
            if y + 4. < top + 1. {
                s.louvres(p, half, [2., 1.3, y, 3.2], false);
                s.block(LOOK.inside, [p.x, p.y, 8.4, 8.4], y - 1., y - 0.6);
            }
        }
        match phase {
            Some("points") => {
                for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                    let foot = point(p + out * half, top);
                    let across = point(out.perp() * half, 0.);
                    let tip = foot + Vec3::Y * 6.4;
                    face(
                        s.m.part(STONE),
                        &[foot - across, foot + across, tip],
                        point(out, 0.),
                    );
                    // Each of the four slopes runs from a gable's tip to a corner.
                    let peak = point(p, top + 17.);
                    for corner in [foot - across, foot + across] {
                        let mid = (tip + corner + peak) / 3. - point(p, top + 5.);
                        let mut out3 = mid;
                        out3.y = 2.;
                        face(s.m.part(SLATE), &[tip, corner, peak], out3);
                    }
                }
                cross(s, p, top + 17., 1.6);
            }
            _ => {
                s.taper(TILES, [p.x, p.y, 8.8, 8.8], top, top + 5.4, [0.1, 0.1]);
            }
        }
    }
}

/// The ladies' palace: plain old walls below, timber and curled gables above.
fn palace(s: &mut Site, old: bool) {
    let walls = Walls {
        wall: if old { STONE } else { PLASTER },
        trim: STONE,
        roof: TILES,
        pane: PANE,
    };
    let plans: &[([f32; 4], [f32; 2])] = if old {
        &[
            ([-34., -22., 34., 11.], [7., 13.]),
            ([-59., -2., 10., 22.], [6., 11.6]),
        ]
    } else {
        &[
            ([-29., -20., 50., 13.], [11., 20.]),
            ([-60., 0., 12., 28.], [10.4, 19.]),
            ([-44., 17., 20., 11.], [9.4, 17.]),
            ([8., -28., 26., 9.], [7.4, 13.4]),
        ]
    };
    for &(plan, y) in plans {
        house(s, walls, plan, y);
    }
    if old {
        return;
    }
    for (x, z, out) in [(-53.8, -20., Vec2::NEG_X), (-60., 14.4, Vec2::Y)] {
        curl(s, Vec2::new(x, z), out);
    }
    s.block(COBBLES, [-46., -1., 16., 22.], 0., LOW);
    if s.near() {
        let p = Vec2::new(-46., -1.);
        s.post(STONE, p, &[(1.3, 0.), (1.3, 1.), (1.5, 1.1)], 10);
    }
}

fn curl(s: &mut Site, p: Vec2, out: Vec2) {
    s.placed(p, facing(out), |s| {
        for (k, w) in [13., 9.6, 6.2, 3.].into_iter().enumerate() {
            let y = 9.6 + 2.7 * k as f32;
            s.block(PLASTER, [0., 0., w, 0.9], y, y + 2.5);
            s.block(STONE, [0., 0., w + 0.5, 1.2], y + 2.5, y + 2.7);
            for u in bays(w - 1., 4 - k) {
                s.square_pane(PANE, Vec3::new(u, y + 0.6, 0.45), Vec2::Y, [1., 1.4]);
            }
        }
    });
}
