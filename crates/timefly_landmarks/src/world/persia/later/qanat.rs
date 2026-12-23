//! The qanat of Gonabad, dug under the Persian kings some 2,500 years ago: 33 km of tunnel that
//! brings water down from the foot of the mountains by nothing but its own weight, with a well
//! every few steps to lift the earth out. The deepest goes down more than 200 m.
//!
//! Steps lead down from a sunken yard to the gallery. `+x` runs up the stream, into the ground.
use super::super::super::super::interiors as kit;
use super::super::super::super::mine::{Hall, Mine, Paint, Tone, noise};
use super::super::super::super::models::Dusk;
use super::super::super::mining::{FRONT_X, START_X, Yard, flight, hang, porch, shut};
use super::*;

pub(in crate::world) const ID: &str = "gonabad-qanat";

const HALF_M: f32 = 1.9;
const HEIGHT_M: f32 = 3.3;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// Where the steps begin and end, and how much they fall for each metre on.
const STEPS: [f32; 2] = [29., 89.];
const FALL: f32 = 0.42;
const DEEP_M: f32 = FLOOR_M - FALL * (STEPS[1] - STEPS[0]);
const END_X: f32 = 205.;
/// The wells over the gallery, and how high each goes before it is shut with a slab.
const WELLS: [f32; 4] = [104., 131., 158., 185.];
const WELL_M: f32 = 23.5;

const CLAY: [Colour; 4] = [
    [122, 92, 66],
    [148, 114, 82],
    [166, 132, 96],
    [182, 150, 112],
];
const TRODDEN: Colour = [140, 112, 82];
const STREAM: Colour = [58, 104, 108];
const OIL: Vec3 = Vec3::new(1.0, 0.62, 0.28);
const DAY: Vec3 = Vec3::new(0.86, 0.94, 1.0);

fn mouthway() -> Hall {
    Hall::level(
        [START_X, STEPS[0] + 1.],
        [-HALF_M, HALF_M],
        FLOOR_M,
        HEIGHT_M,
    )
}

fn way_down() -> Hall {
    Hall {
        fall: FALL,
        ..Hall::level(STEPS, [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn gallery() -> Hall {
    Hall::level([STEPS[1] - 1., END_X], [-HALF_M, HALF_M], DEEP_M, HEIGHT_M)
}

fn well(x: f32) -> Hall {
    let floor = DEEP_M + HEIGHT_M - 0.4;
    Hall::level([x - 1.3, x + 1.3], [-1.3, 1.3], floor, WELL_M - HEIGHT_M)
}

/// Where the branch comes in, and the foot of the mother well.
fn ends() -> [Hall; 2] {
    [
        Hall::level([168., 171.4], [HALF_M - 1., 24.], DEEP_M, HEIGHT_M - 0.2),
        Hall::level([END_X - 1., END_X + 8.], [-4.4, 4.4], DEEP_M, 8.),
    ]
}

fn mine() -> Mine {
    let mut halls = vec![mouthway(), way_down(), gallery()];
    halls.extend(WELLS.map(well));
    halls.extend(ends());
    Mine {
        halls,
        porch: porch(&mouthway()),
        sky: f32::INFINITY,
    }
}

/// Where the steps come out in the yard.
pub(in crate::world) fn mouth() -> super::super::super::super::Mouth {
    let at = |x: f32| Vec3::new(x, FLOOR_M, 0.).as_dvec3();
    super::super::super::super::Mouth {
        ends: [at(START_X), at(58.)],
        half_width_m: HALF_M + 1.,
        height_m: HEIGHT_M + 1.,
    }
}

pub(in crate::world) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let shown = match s.phase? {
        "water" => false,
        "now" => true,
        _ => return None,
    };
    yard(s, shown);
    if !s.full() {
        shut(s, NIGHT, &mouthway());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(TIMBER, false, &gate, [FRONT_X + 0.4, 1.], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 8.,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.34, 0.1, 0.46],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1., &paint);
    mine.collide(&mut s.m);
    flight(s, &way_down(), 86);
    let stream = |s: &mut Site, lo: Vec2, hi: Vec2| {
        kit::deco_box(
            &mut s.m,
            STREAM,
            point(lo, DEEP_M - 0.3),
            point(hi, DEEP_M + 0.16),
        );
    };
    stream(
        s,
        Vec2::new(STEPS[1] + 1., -1.2),
        Vec2::new(END_X + 7., 0.9),
    );
    stream(s, Vec2::new(169., 0.8), Vec2::new(170.6, 23.));
    lamps(s);
    Some(())
}

fn tone(_: Vec3, n: Vec3) -> Tone {
    if n.y > 0.8 {
        Tone::Plain(TRODDEN)
    } else {
        Tone::Beds(CLAY)
    }
}

/// Clay and gravel, laid down flat by old floods.
fn bed(p: Vec3) -> f32 {
    let bend = 1.1 * noise(p * Vec3::new(0.05, 0.1, 0.07));
    noise(Vec3::new(0.03 * p.x, 0.42 * p.y + bend, 0.05 * p.z))
}

/// A yard dug into the plain, with a windlass over a well beside it.
fn yard(s: &mut Site, shown: bool) {
    let yard = Yard {
        stone: BUFF,
        paved: FLAGS,
        trodden: TRODDEN,
        bank: [168, 146, 112],
        bore: mouthway(),
        head: 6.4,
        hill: [5., 0.05],
        far: 42.,
        walls: [5.3, 0.02, 5.6],
    };
    if !yard.build(s) {
        return;
    }
    let floor = FLOOR_M - 0.2;
    if shown {
        s.block(FIRED, [-10., 10.6, 6., 4.6], floor, FLOOR_M + 3.);
        s.block(NIGHT, [-10., 8.26, 1.4, 0.1], FLOOR_M, FLOOR_M + 2.2);
        for x in [-16., -2., 8.] {
            s.tree(Vec2::new(x, -10.5), FLOOR_M, 6.4);
        }
        return;
    }
    // A well: a ring of spoil, two posts, a wheel to wind the bucket up with.
    let p = Vec2::new(-4., 8.6);
    s.ring([152, 122, 90], p, [0.9, 3.2], 0., FLOOR_M + 0.9);
    for side in [-1., 1.] {
        let q = p + Vec2::Y * side * 1.5;
        s.block(TIMBER, [q.x, q.y, 0.24, 0.24], FLOOR_M, FLOOR_M + 2.9);
    }
    s.beam(
        TIMBER,
        point(p - Vec2::Y * 1.7, FLOOR_M + 2.6),
        point(p + Vec2::Y * 1.7, FLOOR_M + 2.6),
        0.13,
    );
    for i in 0..8 {
        let a = radial(i, 8) * 1.1;
        let hub = Vec3::new(p.x, FLOOR_M + 2.6, p.y + 1.1);
        s.rod(TIMBER, hub, hub + Vec3::new(a.x, a.y, 0.), 0.05);
    }
}

/// Oil lamps on the way down, and day in the wells.
fn lamps(s: &mut Site) {
    let down = way_down();
    for x in [36., 50., 64., 78.] {
        let at = Vec3::new(x, down.floor(x) + HEIGHT_M - 0.8, 0.);
        hang(s, &down, OIL * 1.7, at, 8.);
    }
    let deep = gallery();
    for x in [95., 117.5, 144.5, 171.5, 198.] {
        let at = Vec3::new(x, DEEP_M + HEIGHT_M - 0.8, 0.);
        hang(s, &deep, OIL * 1.7, at, 9.);
    }
    for x in WELLS {
        let shaft = well(x);
        let top = shaft.hi.y - 0.9;
        kit::deco_box(
            &mut s.m,
            [232, 240, 246],
            Vec3::new(x - 0.5, top + 0.5, -0.5),
            Vec3::new(x + 0.5, top + 0.86, 0.5),
        );
        hang(s, &shaft, DAY * 2.4, Vec3::new(x, top, 0.), 14.);
        hang(s, &shaft, DAY * 1.2, Vec3::new(x, DEEP_M + 8., 0.), 9.);
    }
    let [branch, mother] = ends();
    hang(
        s,
        &branch,
        OIL * 1.7,
        Vec3::new(169.7, DEEP_M + 2.3, 17.),
        8.,
    );
    hang(
        s,
        &mother,
        DAY * 2.,
        Vec3::new(END_X + 4., DEEP_M + 7., 0.),
        11.,
    );
}

#[cfg(test)]
#[path = "qanat_tests.rs"]
mod tests;
