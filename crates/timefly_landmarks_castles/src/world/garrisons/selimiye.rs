//! The Selimiye Barracks over the Bosphorus: four long ranges round a parade ground, with a tower
//! at each corner. `+x` is toward the lower east range.
use super::*;
use timefly_landmarks_kit::world::anatolia::arch;
use timefly_landmarks_kit::world::masonry::arabia::pane;

const RENDER: Colour = [226, 208, 172];
const TRIM: Colour = [240, 232, 214];
const ROOF: Colour = [180, 100, 72];
const LEAD: Colour = [120, 128, 136];
const YARD: Colour = [198, 184, 154];
const NAVY: Colour = [50, 58, 88];
const FEZ: Colour = [170, 44, 44];
const OLIVE: Colour = [96, 102, 74];

const FLOOR: f32 = 0.6;
/// Half the building each way, and how deep its ranges are.
const HALF: Vec2 = Vec2::new(129., 95.);
const DEEP: f32 = 21.;
const STOREY: f32 = 4.9;

pub(super) fn barracks(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let base = [0., 0., 2. * HALF.x + 8., 2. * HALF.y + 8.];
    s.block(YARD, base, 0., FLOOR);
    let ways = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
    for out in ways {
        let long = 2. * (HALF * out.perp()).length();
        // The ground falls away, so the east range has a floor less.
        let floors = if out == Vec2::X { 2 } else { 3 };
        fronting(s, out * HALF, out, |s| range(s, long, floors));
    }
    if phase != "plain" {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                tower(s, HALF * Vec2::new(x, z));
            }
        }
    }
    yard(s, phase);
}

/// One range, its outer face at `z` 0 looking along `+z`, with an arch through the middle.
fn range(s: &mut Site, long: f32, floors: usize) {
    let eaves = FLOOR + STOREY * floors as f32 + 0.8;
    let mid = -0.5 * DEEP;
    let [wide, crown] = [5., FLOOR + 5.6];
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            let l = 0.5 * (long - wide);
            s.block(
                RENDER,
                [side * 0.5 * (wide + l), mid, l, DEEP],
                FLOOR,
                eaves,
            );
        }
        s.block(RENDER, [0., mid, wide, DEEP], crown, eaves);
    });
    s.with_finish(Finish::Stone, |s| {
        let c = Vec2::new(0., 0.35);
        s.bay(
            TRIM,
            c,
            FLOOR,
            [wide - 0.4, crown - 0.3, eaves + 0.6],
            [3.4, 1.1],
            false,
        );
        s.gable(TRIM, [0., 0.35, 8., 1.1], eaves + 0.6, 2.);
        for k in 1..floors {
            let y = FLOOR + 0.6 + STOREY * k as f32;
            for side in [-1., 1.] {
                let l = 0.5 * long - 4.2;
                s.block(TRIM, [side * (4.2 + 0.5 * l), 0.04, l, 0.3], y, y + 0.3);
            }
        }
    });
    s.with_finish(Finish::RoofTile, |s| {
        masonry::rumelia::hip(&mut s.0, ROOF, [0., mid, long, DEEP], eaves, 4.6);
    });
    for i in (0..(long / 21.) as usize).step_by(s.steps(1, 1, 4)) {
        let x = (i as f32 + 0.5) * 21. - 0.5 * long + 4.;
        s.block(TRIM, [x, mid - 3., 1.1, 1.6], eaves + 2.4, eaves + 6.2);
    }
    if !s.near() {
        return;
    }
    let n = (long / 4.6) as usize;
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 - 0.5) * (long - 8.);
        if x.abs() < 5. {
            continue;
        }
        for k in 0..floors {
            let y = FLOOR + 1.9 + STOREY * k as f32;
            pane(&mut s.0, NIGHT, Vec3::new(x, y, 0.), Vec2::Y, [1.5, 2.5]);
            // Corridors with arches run round the yard.
            if x.abs() < 0.5 * long - DEEP - 1. {
                let at = Vec3::new(x, y - 0.4, -DEEP);
                if s.full() {
                    s.relief(NIGHT, at, Vec2::NEG_Y, &arch(2.6, 3.2, false, 3), 0.06);
                } else {
                    pane(&mut s.0, NIGHT, at, Vec2::NEG_Y, [2.6, 3.]);
                }
            }
        }
    }
}

/// A corner tower of seven storeys, square, with a thinner top and a cap of lead.
fn tower(s: &mut Site, p: Vec2) {
    let wide = 9.6;
    let top = FLOOR + 5. * STOREY + 1.2;
    s.with_finish(Finish::Plaster, |s| {
        s.block(RENDER, [p.x, p.y, wide, wide], 0., top);
        s.block(RENDER, [p.x, p.y, 6.4, 6.4], top, top + 8.4);
    });
    s.with_finish(Finish::Stone, |s| {
        for (y, w) in [
            (top - 0.4, wide),
            (top + 8., 6.4),
            (FLOOR + 3. * STOREY, wide),
        ] {
            s.block(TRIM, [p.x, p.y, w + 1., w + 1.], y, y + 0.5);
        }
    });
    s.with_finish(Finish::PaintedSteel, |s| {
        let y = top + 8.5;
        let cap = [
            (3.9, y),
            (3.5, y + 1.6),
            (1.9, y + 3.),
            (0.7, y + 3.8),
            (0.25, y + 6.6),
            (0., y + 8.4),
        ];
        s.post(LEAD, p, &cap, s.steps(16, 8, 8));
    });
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        for k in 0..7 {
            if k < 3 && out.dot(p) < 0. {
                continue;
            }
            let (half, offs): (f32, &[f32]) = if k < 5 {
                (0.5 * wide, &[-2.4, 2.4])
            } else {
                (3.2, &[-1.3, 1.3])
            };
            let y = if k < 5 {
                FLOOR + 1.9 + STOREY * k as f32
            } else {
                top + 1. + 3.7 * (k - 5) as f32
            };
            for &u in offs {
                let at = point(p + out * half + out.perp() * u, y);
                pane(&mut s.0, NIGHT, at, out, [1.3, 2.3]);
            }
        }
    }
}

/// The parade ground: soldiers drawn up in blocks, and avenues of trees round them.
fn yard(s: &mut Site, phase: &str) {
    let (coat, cap) = if phase == "now" {
        (OLIVE, OLIVE)
    } else {
        (NAVY, FEZ)
    };
    let blocks = [(-56., -18.), (-20., -18.), (20., -18.), (56., -18.)];
    for (x, z) in blocks.into_iter().take(s.steps(4, 2, 0)) {
        for i in 0..32 {
            let p = Vec2::new(x + 1.7 * (i % 8) as f32 - 6., z + 2. * (i / 8) as f32);
            s.figure(coat, p, FLOOR, 1.65);
            if cap != coat {
                s.block(cap, [p.x, p.y, 0.3, 0.3], FLOOR + 1.6, FLOOR + 1.82);
            }
        }
    }
    let inner = HALF - Vec2::splat(DEEP + 9.);
    for i in 0..s.steps(13, 9, 5) {
        let n = s.steps(13, 9, 5) - 1;
        let x = inner.x * (2. * i as f32 / n as f32 - 1.);
        if x.abs() < 7. {
            continue;
        }
        for side in [-1., 1.] {
            let h = 7. + 3. * spread(i * 7 + (side + 1.) as usize);
            s.tree(Vec2::new(x, side * inner.y), h, 0.42 * h);
        }
    }
    s.rod(
        TRIM,
        Vec3::new(0., FLOOR, 8.),
        Vec3::new(0., FLOOR + 17., 8.),
        0.14,
    );
    let at = [2.6, 8., 5., 0.06];
    s.block(FEZ, at, FLOOR + 13.4, FLOOR + 16.8);
    if s.near() {
        let disc = |r: f32| -> Vec<Vec2> { (0..12).map(|i| r * radial(i, 12)).collect() };
        for out in [Vec2::Y, Vec2::NEG_Y] {
            let across = point(out.perp(), 0.);
            let mid = Vec3::new(2.4, FLOOR + 15.1, 8.) + point(out * 0.03, 0.);
            s.relief(TRIM, mid, out, &disc(0.95), 0.03);
            // The crescent's bite is toward the fly whichever side of the flag this is.
            let bite = mid + across * 0.28 * across.x.signum();
            s.relief(FEZ, bite, out, &disc(0.76), 0.05);
        }
    }
}
