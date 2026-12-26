//! The Hassan tower in Rabat, 44 m of a minaret meant to reach 60 or 80, over the columns of a
//! mosque that would have been the biggest in the west. The sultan died in 1199, and that was that.
//!
//! `+x` is north-east by east, `+z` toward Mecca as the builders had it.
use super::*;

const SANDSTONE: Colour = [196, 134, 92];
const TRIM: Colour = [172, 112, 76];
const DRUM: Colour = [206, 184, 154];
const PISE: Colour = [186, 142, 104];
const PAVED: Colour = [212, 192, 160];
/// The mosque's middle, and half its width and length.
const MID: f32 = -3.;
const HALF: Vec2 = Vec2::new(69.5, 91.5);
const TOWER: Vec2 = Vec2::new(0., -102.);

pub(super) fn mosque(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let field = if stage == "now" { PAVED } else { DUST };
    s.block(field, [0., 0., 148., 228.], 0., LOW);
    tower(s);
    columns(s, stage);
    walls(s, stage);
    if stage == "now" {
        mausoleum(s);
    }
}

fn tower(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(SANDSTONE, [TOWER.x, TOWER.y, 16.2, 16.2], 0., 44.);
    });
    for (i, out) in WAYS.into_iter().enumerate() {
        let q = TOWER + out * 8.1;
        // Three storeys of arches, each side its own way, and a net of stone over them.
        s.panel(TRIM, q, out, [7.4, 11.], 8. + (i % 2) as f32);
        s.panel(NIGHT, q + out * 0.08, out, [2., 3.6], 9.4);
        if s.near() {
            for x in [-4.6, 0., 4.6] {
                let p = q + out.perp() * x;
                s.panel(TRIM, p, out, [3.6, 6.4], 21.5);
                s.panel(NIGHT, p + out * 0.08, out, [1., 2.6], 22.6);
            }
        }
        sebka(s, TRIM, point(q, 29.4), out, [13.6, 12.4], 6);
        for x in [-7.6, 7.6] {
            let p = q + out.perp() * x;
            s.block(TRIM, [p.x, p.y, 0.7, 0.7], 6., 43.);
        }
    }
    s.block(TRIM, [TOWER.x, TOWER.y, 16.5, 16.5], 42.2, 43.);
}

/// 348 columns of stone drums.
fn columns(s: &mut Site, stage: &str) {
    let n = s.steps(8, 5, 4);
    for i in 0..18 {
        for k in 0..19 {
            let seed = i * 19 + k;
            let p = Vec2::new(7.3 * (i as f32 - 8.5), MID - 80. + 8.7 * k as f32);
            let h = match stage {
                "works" => 5.6 + 0.8 * spread(seed),
                "quake" if spread(seed * 3) < 0.45 => continue,
                "quake" => 0.6 + 2. * spread(seed * 7).powi(2),
                _ => 1.4 + 2.4 * spread(seed * 7),
            };
            s.post(DRUM, p, &[(0.78, 0.), (0.76, LOW + h)], n);
            if stage == "quake" && s.full() && seed % 4 == 0 {
                // A drum that rolled away.
                let a = point(p + Vec2::new(2., 1.), LOW + 0.5);
                s.beam(DRUM, a, a + Vec3::new(1.1, 0., 0.6), 0.6);
            }
        }
    }
}

/// The mosque's walls of rammed earth, begun and never finished.
fn walls(s: &mut Site, stage: &str) {
    let corner =
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|p| Vec2::from(p) * HALF + Vec2::Y * MID);
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        let n = 8;
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            let seed = i * 11 + k;
            if spread(seed * 3) < 0.22 {
                continue;
            }
            // The tower fills the middle of the north side.
            if i == 0 && (3..5).contains(&k) {
                continue;
            }
            let h = match stage {
                "works" => [5., 8.5],
                "quake" => [1.2, 6.],
                _ => [2., 7.],
            };
            worn_wall(s, PISE, [at(k), at(k + 1)], 1.7, h, seed);
        }
    }
}

/// The tomb of Mohammed V, white under a green roof, and the mosque beside it, on their terrace.
fn mausoleum(s: &mut Site) {
    let marble = [240, 238, 230];
    s.block(PAVED, [28., 100., 88., 26.], 0., 2.6);
    s.placed(Vec2::new(54., 99.), 0., |s| {
        s.block(marble, [0., 0., 20., 20.], 2.6, 4.);
        if s.near() {
            for out in WAYS {
                s.placed(out * 8.6, facing(out), |s| {
                    for x in [-5., 0., 5.] {
                        s.bay(marble, Vec2::X * x, 4., [3.6, 9., 11.4], [1.4, 1.2], false);
                    }
                });
            }
        }
        s.block(marble, [0., 0., 13., 13.], 4., 13.);
        s.block(marble, [0., 0., 18.4, 18.4], 11.4, 12.6);
        s.taper(GLAZE, [0., 0., 17., 17.], 12.6, 21., [2., 2.]);
        s.post(
            [204, 170, 84],
            Vec2::ZERO,
            &[(0.5, 21.), (0.3, 22.), (0., 23.6)],
            6,
        );
    });
    s.block(marble, [6., 99., 38., 20.], 2.6, 9.);
    for z in [94.5, 103.5] {
        s.taper(GLAZE, [6., z, 38., 9.], 9., 11.6, [37., 0.3]);
    }
    if s.near() {
        let ends = [Vec2::new(-12., 89.), Vec2::new(24., 89.)];
        s.blind(NIGHT, ends, Vec2::NEG_Y, 9, [2.8, 2.4, 4.4]);
    }
}
