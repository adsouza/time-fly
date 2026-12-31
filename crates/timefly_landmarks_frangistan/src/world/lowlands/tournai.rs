//! Tournai's cathedral: a long low nave of round arches, five towers in a bunch over the middle, and a
//! choir from a hundred years later that is as long as the nave and much taller. `+x` is the altar.
use super::super::france::church::{Church, Look};
use super::super::france::fronts::{portal, spire};
use super::*;

const STONE: Colour = [168, 170, 168];
const LOOK: Look = Look {
    stone: STONE,
    inside: [196, 196, 190],
    roof: SLATE,
    pane: PANE,
    glass: [[196, 210, 216], [214, 204, 172]],
    pointed: false,
    pictures: false,
};
/// The nave, the transept and the first, short choir.
const NAVE: Church = Church {
    look: LOOK,
    west: -61.,
    bay: 5.9,
    bays: 9,
    cross: 14.,
    arm: 30.,
    wing: 0.,
    choir: 2,
    nave: 5.8,
    side: 12.6,
    chevet: 12.6,
    arcade: 6.6,
    aisle: 9.4,
    sill: 16.4,
    wall: 24.,
    vault: 23.,
    ridge: 32.,
    facets: 7,
    chapel: 0.,
    flying: 0,
    gallery: true,
    outer: None,
};
/// The choir of 1255.
const CHOIR: Church = Church {
    look: Look {
        pointed: true,
        pictures: true,
        glass: [[92, 118, 178], [178, 72, 66]],
        ..LOOK
    },
    west: 6.1,
    bay: 6.1,
    bays: 0,
    cross: 0.,
    choir: 7,
    nave: 6.6,
    side: 15.,
    chevet: 15.,
    arcade: 13.,
    aisle: 15.,
    sill: 19.4,
    wall: 32.4,
    vault: 33.,
    ridge: 42.,
    facets: 5,
    chapel: 3.4,
    flying: 1,
    gallery: true,
    ..NAVE
};

pub(super) fn cathedral(s: &mut Site) {
    let late = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        if late {
            Church { choir: 0, ..NAVE }.body(s);
            CHOIR.build(s);
        } else {
            NAVE.build(s);
        }
        west_front(s, late);
        ends(s);
        towers(s);
    });
}

fn west_front(s: &mut Site, late: bool) {
    let x = NAVE.west;
    portal(s, LOOK, Vec2::new(x - 1.6, 0.), [2.8, 6.4], [13., 9., 2.6]);
    for side in [-1., 1.] {
        s.block(STONE, [x - 0.3, side * 9.6, 2., 6.2], 0., 13.);
        for (r, hi) in [(1.7, 28.), (1.3, 14.)] {
            let z = side * if hi > 20. { 6.6 } else { 12.4 };
            s.post(
                STONE,
                Vec2::new(x - 0.4, z),
                &[(r, 0.), (r, hi)],
                s.steps(10, 8, 6),
            );
            s.steep(
                SLATE,
                Vec2::new(x - 0.4, z),
                [r + 0.3, hi, hi + 5.],
                s.steps(10, 8, 6),
            );
        }
    }
    s.block(STONE, [x - 0.3, 0., 1.6, 13.], 9., 24.);
    s.roof_end(STONE, x - 0.3, 6.6, [24., 32.], 1.4);
    s.round_window(
        STONE,
        [[84, 100, 150], [150, 76, 70]],
        Vec3::new(x - 1.2, 17., 0.),
        Vec2::NEG_X,
        3.4,
    );
    if late {
        // A porch of pointed arches from the fourteenth century.
        for i in 0..5 {
            let z = 4.6 * (i as f32 - 2.);
            s.bay_west(Vec2::new(x - 6., z), [3.4, 6.2, 8.4]);
        }
        for side in [-1., 1.] {
            s.block(STONE, [x - 4., side * 11.6, 4.6, 0.9], 0., 8.4);
        }
        s.taper(SLATE, [x - 3.8, 0., 5., 24.2], 8.4, 11., [0.4, 24.2]);
    }
}

impl Site<'_> {
    /// One pointed arch of the porch: how wide and high it is, and the top of its wall.
    fn bay_west(&mut self, at: Vec2, [wide, crown, top]: [f32; 3]) {
        self.placed(at, 0.5 * PI, |s| {
            s.bay(
                STONE,
                Vec2::ZERO,
                0.,
                [wide, crown, top],
                [4.6 - wide, 0.9],
                true,
            );
        });
    }
}

/// A round end with three rows of windows on each arm of the transept.
fn ends(s: &mut Site) {
    for side in [-1., 1.] {
        let p = Vec2::new(0., side * NAVE.arm);
        let n = s.steps(20, 14, 10);
        s.post(STONE, p, &[(6.9, 0.), (6.9, 22.)], n);
        s.post(SLATE, p, &[(7.4, 22.), (0.4, 30.)], n);
        let k = s.steps(9, 7, 4);
        for i in 0..k {
            let v = Vec2::from_angle(side * PI * (i as f32 + 0.5) / k as f32);
            for (y, h) in [(3., 4.), (9.4, 3.), (15., 4.4)] {
                s.light(PANE, point(p + v * 6.9, y), v, [1.4, h], false);
            }
        }
        s.post(tone(STONE, -14), p, &[(7.2, 13.), (7.2, 13.7)], n);
    }
}

/// Four square towers at the corners of the crossing and a fifth, lower and wider, between them. No
/// two are quite the same.
fn towers(s: &mut Site) {
    for (i, (sx, sz)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(sx * 11., sz * 13.4);
        let half = 4.1;
        s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 0., 60.);
        for (k, y) in [24.5, 33.5, 42.5, 51.5].into_iter().enumerate() {
            // The two eastern ones are younger, and their arches come to a point.
            let pointed = sx > 0. && k > 1 || i == 3 && k == 3;
            s.louvres(p, half, [[2., 3., 3., 3.][k], 1.4, y, 6.4], pointed);
            if s.near() {
                s.block(
                    tone(STONE, 14),
                    [p.x, p.y, 2. * half + 0.6, 2. * half + 0.6],
                    y - 1.2,
                    y - 0.6,
                );
            }
        }
        for k in 0..if s.near() { 4 } else { 0 } {
            let v = Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * half * 1.36;
            s.steep(SLATE, p + v, [0.9, 60., 66.], 4);
        }
        spire(s, SLATE, p, [4.4, 60., 81.4]);
    }
    s.block(STONE, [0., 0., 13.4, 13.4], 23., 45.);
    s.louvres(Vec2::ZERO, 6.7, [3., 1.9, 35., 6.6], false);
    s.steep(SLATE, Vec2::ZERO, [8.6, 45., 66.], 8);
}
