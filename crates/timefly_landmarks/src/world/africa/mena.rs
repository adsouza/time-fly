//! Abu Mena, the desert town of pilgrims to Saint Menas: his church over the tomb, the baptistery
//! to its west and the great basilica to its east. `+x` runs east by north, toward the altars.
use super::*;

const STONE: Colour = [214, 194, 154];
const WORN_STONE: Colour = [192, 170, 130];
const LO: f32 = 0.62;
/// The great basilica's hall and the cross arm before its altar.
const HALL: [f32; 4] = [18., 0., 44., 27.];
const ARM: [f32; 4] = [46.5, 0., 15., 50.];
/// The nave between the columns is "more than 14 m wide".
const NAVE: f32 = 14.6;
/// The church over the tomb, and the baptistery.
const TOMB: [f32; 4] = [-20., 0., 30., 24.];
const FONT: [f32; 4] = [-47., 0., 22., 20.];

pub(super) fn shrine(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("first") => first(s),
        Some("basilica") => {
            basilica(s);
            martyr(s);
            baptistery(s);
            court(s);
        }
        Some("small") => {
            ruins(s, 1.3);
            // The monks' last church, put up over the tomb from the old stones.
            church(s, TOMB, 8.6, [4., 4.4]);
        }
        Some("ruin") => ruins(s, 2.4),
        _ => ruins(s, 1.),
    });
}

/// A small hall over the grave, with tents round it.
fn first(s: &mut Site) {
    church(s, [-20., 0., 18., 12.], 5.2, [3., 3.]);
    s.block(EARTH, [-20., 0., 34., 28.], 0., 0.63);
    for i in 0..12 {
        let p = radial(i, 12) * Vec2::new(27., 17.) + Vec2::new(-20. + 6. * spread(i), 0.);
        s.taper(PLASTER, [p.x, p.y, 4.4, 3.6], 0., 2.4, [0.1, 2.6]);
    }
}

/// A plain church `[x, z, l, w]` with aisles, its roofs of wood and tile, `h` to the eaves.
fn church(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32, door: [f32; 2]) {
    let lo = LO;
    s.block(PATCH, [x, z, l - 0.4, w - 0.4], 0., lo);
    let side_h = lo + 0.6 * h;
    s.room(
        STONE,
        [x, z, l, w],
        0.9,
        [0., side_h],
        [door, NONE, NONE, NONE],
    );
    let nave = 0.52 * w;
    for side in [-1., 1.] {
        let v = z + side * 0.5 * nave;
        let ends = [-0.42 * l, 0.36 * l].map(|u| Vec2::new(x + u, v));
        let n = (l / 3.4) as usize;
        s.row(MARBLE, ends, n, lo, [0.034 * h + 0.06, 0.5 * h], 1.);
        s.block(STONE, [x, v, l - 1., 0.7], lo + 0.5 * h, lo + h);
        if s.near() {
            for i in 0..n {
                let u = x + 0.8 * l * ((i as f32 + 0.5) / n as f32 - 0.5);
                let at = Vec3::new(u, lo + 0.75 * h, v + side * 0.35);
                let line = arch(0.9, 0.16 * h, false, 3);
                s.relief(DARK, at, Vec2::Y * side, &line, 0.05);
            }
        }
        // The aisle's roof leans on the nave.
        let (a, b) = (v + side * 0.35, z + side * (0.5 * w + 0.3));
        let line = [
            Vec2::new(b, side_h),
            Vec2::new(a, lo + 0.72 * h),
            Vec2::new(a, lo + 0.72 * h + 0.25),
            Vec2::new(b, side_h + 0.25),
        ];
        s.with_finish(Finish::RoofTile, |s| {
            crate::parts::slab(
                s.m.part(CLAY_TILE),
                x - 0.5 * l - 0.2,
                x + 0.5 * l + 0.2,
                &line,
            );
        });
        s.m.collide(
            Vec3::new(x, lo + 0.68 * h, 0.5 * (a + b)),
            Vec3::new(l, 0.14 * h, (b - a).abs()),
        );
    }
    for side in [-1., 1.] {
        let at = [x + side * 0.5 * (l - 0.9), z, 0.9, nave + 0.7];
        s.block(STONE, at, side_h, lo + h);
    }
    let rise = 0.24 * nave;
    s.gable(STONE, [x, z, l - 0.2, nave + 0.5], lo + h, rise - 0.1);
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(CLAY_TILE, [x, z, l + 0.2, nave + 1.4], lo + h + 0.05, rise);
    });
    apse(
        s,
        Vec2::new(x + 0.5 * l - 0.4, z),
        0.33 * nave,
        lo + 0.78 * h,
    );
}

/// The round end behind an altar, under its half dome.
fn apse(s: &mut Site, p: Vec2, r: f32, top: f32) {
    s.roundel(STONE, p.into(), &[(r, 0.), (r, top)]);
    s.roundel(
        CLAY_TILE,
        p.into(),
        &[
            (r + 0.25, top),
            (0.7 * r, top + 0.5 * r),
            (0., top + 0.75 * r),
        ],
    );
}

fn basilica(s: &mut Site) {
    let [x, z, l, w] = HALL;
    let h = 13.;
    s.block(PATCH, [x, z, l - 0.4, w - 0.4], 0., LO);
    s.room(STONE, HALL, 1., [0., LO + 8.], [[4., 5.], NONE, NONE, NONE]);
    let v = 0.5 * NAVE;
    for side in [-1., 1.] {
        let ends = [x - 0.5 * l + 2.4, x + 0.5 * l - 1.].map(|u| Vec2::new(u, side * v));
        s.row(MARBLE, ends, 13, LO, [0.42, 6.], 1.);
        s.block(STONE, [x, side * v, l, 0.8], LO + 6., LO + h);
        for i in 0..13 {
            let u = x + 3.2 * (i as f32 - 6.);
            let line = arch(1.4, 2.3, false, s.steps(4, 2, 1));
            let at = Vec3::new(u, LO + 10., side * (v + 0.4));
            s.relief(DARK, at, Vec2::Y * side, &line, 0.05);
            let low = Vec3::new(u, LO + 4.2, side * 0.5 * w);
            s.relief(DARK, low, Vec2::Y * side, &line, 0.05);
        }
        let (a, b) = (side * (v + 0.4), side * (0.5 * w + 0.4));
        let line = [
            Vec2::new(b, LO + 8.),
            Vec2::new(a, LO + 9.8),
            Vec2::new(a, LO + 10.1),
            Vec2::new(b, LO + 8.3),
        ];
        s.with_finish(Finish::RoofTile, |s| {
            crate::parts::slab(s.m.part(CLAY_TILE), x - 0.5 * l - 0.3, x + 0.5 * l, &line);
        });
        s.m.collide(
            Vec3::new(x, LO + 9., 0.5 * (a + b)),
            Vec3::new(l, 2., (b - a).abs()),
        );
    }
    s.block(
        STONE,
        [x - 0.5 * l + 0.5, z, 1., NAVE + 0.8],
        LO + 8.,
        LO + h,
    );
    s.gable(STONE, [x, z, l - 0.2, NAVE + 0.8], LO + h, 3.1);
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(CLAY_TILE, [x, z, l + 0.3, NAVE + 1.8], LO + h + 0.05, 3.3);
    });
    // The cross arm, roofed the other way.
    let [x, z, l, w] = ARM;
    s.block(PATCH, [x, z, l - 0.4, w - 0.4], 0., LO);
    let way_in = [NAVE - 1., 10.];
    s.room(
        STONE,
        ARM,
        1.,
        [0., LO + h],
        [way_in, NONE, [2., 3.4], [2., 3.4]],
    );
    s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
        s.gable(STONE, [0., 0., w - 0.2, l - 0.2], LO + h, 3.1);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [0., 0., w + 0.6, l + 0.8], LO + h + 0.05, 3.3);
        });
    });
    for side in [-1., 1.] {
        for i in 0..3 {
            let u = side * (9.6 + 5.4 * i as f32);
            for (out, face) in [(1., 0.5 * l), (-1., -0.5 * l)] {
                if out < 0. && i == 0 {
                    continue;
                }
                let line = arch(1.6, 3.2, false, s.steps(4, 2, 1));
                let at = Vec3::new(x + face, LO + 8., u);
                s.relief(DARK, at, Vec2::X * out, &line, 0.05);
            }
        }
    }
    apse(s, Vec2::new(x + 0.5 * l - 0.6, z), 5., LO + 9.5);
    // The canopy over the altar.
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.smooth_column(MARBLE, Vec2::new(x + 1.6 * u, 1.6 * v), LO, [0.18, 3.4]);
    }
    s.taper(GILT, [x, 0., 4., 4.], LO + 3.4, LO + 5.2, [0.2, 0.2]);
}

/// Four round bays swell from the church over the tomb, as pilgrims saw it in the sixth century.
fn martyr(s: &mut Site) {
    let [x, z, l, w] = TOMB;
    let h = LO + 7.4;
    s.block(PATCH, [x, z, l - 0.6, w - 0.6], 0., LO);
    s.room(STONE, TOMB, 1., [0., h], [[3., 3.6], [3., 3.6], NONE, NONE]);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(
            CLAY_TILE,
            [x, z, l + 0.6, w + 0.6],
            h,
            h + 1.6,
            [14.4, 14.4],
        );
    });
    s.block(STONE, [x, z, 12.6, 12.6], h + 1.2, h + 5.4);
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let at = point(Vec2::new(x, z) + out * 6.3, h + 2.4);
        s.lights_in(at, out);
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(CLAY_TILE, [x, z, 13.8, 13.8], h + 5.4, h + 8.6, [0.2, 0.2]);
    });
}

/// An eight-sided room under a dome, with the font in its floor.
fn baptistery(s: &mut Site) {
    let [x, z, l, w] = FONT;
    let h = LO + 5.6;
    s.block(PATCH, [x, z, l - 0.6, w - 0.6], 0., LO);
    s.room(
        STONE,
        FONT,
        0.9,
        [0., h],
        [[2.6, 3.2], [2.6, 3.2], NONE, NONE],
    );
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(
            CLAY_TILE,
            [x, z, l + 0.5, w + 0.5],
            h,
            h + 0.7,
            [l - 6., w - 6.],
        );
    });
    let side = 6.2;
    let ring: Vec<_> = (0..8)
        .map(|i| Vec2::new(x, z) + radial(2 * i + 1, 16) * side)
        .collect();
    s.polygon(STONE, &ring, h + 0.4, h + 3.6);
    s.dome_on(PLASTER, [x, z], h + 3.6, 5.7, 3.8);
    // The font itself, a round basin with steps down into it.
    s.ring(MARBLE, Vec2::new(x, z), [1.1, 1.7], LO, LO + 0.5);
}

/// The pilgrims' square on the north, with its covered walks.
fn court(s: &mut Site) {
    let [x, z, l, w] = [-14., -22., 58., 15.];
    s.block(PATCH, [x, z, l, w], 0., LO - 0.01);
    let ends = [-27., 27.].map(|u| Vec2::new(x + u, z - 4.4));
    s.row(MARBLE, ends, 15, LO, [0.26, 3.6], 1.);
    s.block(STONE, [x, z - 4.4, l, 0.6], LO + 3.6, LO + 4.2);
    s.block(STONE, [x, z - 7.2, l, 0.6], 0., LO + 4.8);
    s.with_finish(Finish::RoofTile, |s| {
        s.block(CLAY_TILE, [x, z - 5.8, l + 0.4, 3.5], LO + 4.8, LO + 5.1);
    });
}

/// Foundations and stumps of the whole row of churches, some `mean` metres high.
fn ruins(s: &mut Site, mean: f32) {
    let c = WORN_STONE;
    let mut shell = |[x, z, l, w]: [f32; 4]| {
        s.block(EARTH, [x, z, l - 1., w - 1.], 0., LO);
        s.rooms_broken(c, [x, z, l, w], 1., LO + mean);
    };
    shell(HALL);
    shell(ARM);
    shell(FONT);
    if s.phase != Some("small") {
        let [x, z, l, w] = TOMB;
        s.block(EARTH, [x, z, l - 1., w - 1.], 0., LO);
        s.rooms_broken(c, TOMB, 1., LO + mean);
    }
    let [x, _, l, _] = HALL;
    for side in [-1., 1.] {
        let ends = [x - 0.5 * l + 2.4, x + 0.5 * l - 1.].map(|u| Vec2::new(u, side * 0.5 * NAVE));
        s.row(MARBLE, ends, 13, LO, [0.42, 6.], 0.07 * mean);
        let [ax, _, al, _] = ARM;
        s.broken(c, [ax, side * 8., al - 2., 0.9], 0., LO + 0.7 * mean);
    }
    let [ax, _, al, _] = ARM;
    let n = s.steps(12, 6, 4);
    let end = Vec2::new(ax + 0.5 * al - 0.6, 0.);
    s.bow(
        c,
        end,
        [4.6, 0.9],
        [-0.5 * PI, 0.5 * PI],
        n,
        [0., LO + 1.5 * mean],
    );
    let font = Vec2::new(FONT[0], FONT[1]);
    s.bow(c, font, [5.8, 0.8], [0., TAU], 8, [0., LO + 1.1 * mean]);
    s.ring(MARBLE, font, [1.1, 1.7], LO, LO + 0.5);
    let n = s.steps(110, 48, 14);
    s.strewn(c, [0., -4., 116., 52.], 0., n, 0.9);
}

impl Site<'_> {
    /// Three round-headed windows in the tower's side at `at`.
    fn lights_in(&mut self, at: Vec3, out: Vec2) {
        let line = arch(1.2, 2.2, false, self.steps(4, 2, 1));
        for i in -1..=1 {
            let u = point(out.perp(), 0.) * 3.6 * i as f32;
            self.relief(DARK, at + u, out, &line, 0.05);
        }
    }
}
