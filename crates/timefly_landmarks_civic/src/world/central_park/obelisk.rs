//! Cleopatra's Needle: the obelisk that Thutmose III raised at Heliopolis some 3,500 years ago, which
//! has stood on Greywacke Knoll since January 1881. Before that it stood in Alexandria.
use super::*;

const ASWAN: Colour = [178, 158, 138];
const CUT: Colour = [138, 112, 92];
const BASE: Colour = [176, 162, 146];
const STEPS: Colour = [168, 160, 150];
const CRAB: Colour = [62, 62, 54];
const PAVING: Colour = [150, 142, 134];

pub(super) fn needle(s: &mut Site) {
    let y = GROUND;
    let eight = |r: f32| -> Vec<Vec2> { (0..8).map(|k| radial(k, 8) * r).collect() };
    s.placed(Vec2::ZERO, PI / 8., |s| {
        s.with_finish(Finish::Stone, |s| {
            s.polygon(PAVING, &eight(10.5), 0., y + 0.08);
            s.polygon(STEPS, &eight(5.2), 0., y + 0.25);
        });
        for k in 0..8 {
            // A low railing round it, open on the side of the path from the south-west.
            if k == 4 || !s.near() {
                continue;
            }
            let [a, b] = [radial(k, 8) * 10.2, radial(k + 1, 8) * 10.2];
            for up in [0.45, 0.95] {
                s.rod(CRAB, point(a, y + up), point(b, y + up), 0.03);
            }
            for i in 0..6 {
                let p = a.lerp(b, i as f32 / 6.);
                s.rod(CRAB, point(p, y), point(p, y + 0.98), 0.03);
            }
        }
    });
    s.with_finish(Finish::Stone, |s| {
        s.block(STEPS, [0., 0., 6.4, 6.4], 0., y + 0.55);
        s.block(STEPS, [0., 0., 5.4, 5.4], y + 0.55, y + 0.95);
        s.block(STEPS, [0., 0., 4.5, 4.5], y + 0.95, y + 1.35);
        s.taper(BASE, [0., 0., 2.95, 2.95], y + 1.35, y + 3.5, [2.8, 2.8]);
    });
    let foot = y + 3.75;
    for x in [-0.95, 0.95] {
        for z in [-0.95, 0.95] {
            // The Romans' bronze crabs, that hold up its broken corners.
            s.block(CRAB, [x, z, 0.62, 0.62], y + 3.5, foot + 0.12);
            if s.full() {
                let out = Vec2::new(x, z).signum();
                for claw in [Vec2::new(1.4, 0.8), Vec2::new(0.8, 1.4)] {
                    let tip = Vec2::new(x, z) + 0.36 * claw * out;
                    s.rod(CRAB, Vec3::new(x, y + 3.65, z), point(tip, y + 3.52), 0.08);
                }
            }
        }
    }
    let (shoulder, tip) = (foot + 19.1, foot + 21.);
    // Its foot is worn round.
    s.taper(ASWAN, [0., 0., 2.05, 2.05], foot, foot + 0.5, [2.36, 2.36]);
    s.taper(
        ASWAN,
        [0., 0., 2.36, 2.36],
        foot + 0.5,
        shoulder,
        [1.6, 1.6],
    );
    s.taper(ASWAN, [0., 0., 1.6, 1.6], shoulder, tip, [0.04, 0.04]);
    if s.near() {
        carvings(s, [foot + 1.2, shoulder - 0.4]);
    }
}

/// Three columns of signs down each side, worn nearly smooth low on the sides that met the weather.
fn carvings(s: &mut Site, [lo, hi]: [f32; 2]) {
    let rows = s.steps(26, 12, 0);
    for (side, way) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        for i in 0..rows {
            let share = (i as f32 + 0.5) / rows as f32;
            let y = lo + (hi - lo) * share;
            let half = 0.5 * (2.36 + (1.6 - 2.36) * (y - lo + 0.7) / (hi - lo + 1.1));
            let wall = Wall::new((way * (half + 0.012)).into(), way.into(), s.lod);
            for column in 0..3 {
                let sign = (side * 31 + i * 7 + column * 13) % 11;
                if share < 0.3 && sign % 3 == 0 {
                    continue;
                }
                let u = (column as f32 - 1.) * 0.6 * half;
                let step = (hi - lo) / rows as f32;
                let (w, h, head) = match sign {
                    0 | 5 => (0.36, 0.72, Head::Round),
                    1 | 7 => (0.1, 0.62, Head::Flat),
                    2 | 8 => (0.38, 0.12, Head::Flat),
                    3 => (0.3, 0.3, Head::Round),
                    4 | 9 => (0.34, 0.26, Head::Pointed),
                    _ => (0.2, 0.5, Head::Pointed),
                };
                let tall = h * step;
                let sign = Opening::new(u, w * half * 1.4, y - 0.5 * tall, y + 0.5 * tall, head);
                wall.pane(s.m.part(CUT), sign, 0.01);
            }
        }
    }
}
