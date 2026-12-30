//! The biggest birds that ever walked: Australia's thunderbirds, New Zealand's giant moa and
//! Madagascar's elephant birds. None of them could fly, and only the thunderbirds had anything
//! left of a wing.

use super::*;
use coat::Skin;
use giants::sweep;
use legs::Shanks;
use timefly_core::fauna::cenozoic::Species;
use timefly_geom::loft;

/// How a great bird is built (model m, which are its own metres).
struct Look {
    /// The body from its rump to its breast: how far ahead, how high, half as tall and half as
    /// broad.
    body: &'static [[f32; 4]],
    /// The neck from the shoulders to the skull: how far ahead, how high and how thick.
    neck: &'static [[f32; 3]],
    /// Its head's half length, half height and half breadth.
    head: [f32; 3],
    /// How far ahead of the skull's middle and how high its beak runs, its half height and its
    /// half breadth.
    beak: &'static [[f32; 4]],
    legs: Shanks,
    nod: f32,
    coat: [u8; 3],
    /// The bare skin of its shanks, and its beak.
    shank: [u8; 3],
    horn: [u8; 3],
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// *Dromornis*: a goose's cousin as tall as an elephant bird, with a beak as deep as its skull.
const THUNDERBIRD: Look = Look {
    body: &[
        [-1.24, 1.2, 0.03, 0.03],
        [-1.06, 1.36, 0.17, 0.17],
        [-0.72, 1.56, 0.42, 0.38],
        [-0.3, 1.55, 0.55, 0.52],
        [0.12, 1.56, 0.56, 0.52],
        [0.45, 1.64, 0.45, 0.4],
        [0.68, 1.74, 0.28, 0.24],
        [0.8, 1.8, 0.06, 0.06],
    ],
    neck: &[
        [0.4, 1.7, 0.33],
        [0.68, 1.95, 0.2],
        [0.8, 2.25, 0.145],
        [0.86, 2.52, 0.14],
        [0.95, 2.66, 0.15],
    ],
    head: [0.23, 0.18, 0.15],
    beak: &[
        [0.06, -0.01, 0.165, 0.1],
        [0.2, 0.01, 0.185, 0.088],
        [0.36, 0., 0.165, 0.07],
        [0.5, -0.05, 0.105, 0.05],
        [0.58, -0.11, 0.03, 0.02],
    ],
    legs: Shanks {
        joints: [
            v(-0.14, 1.5, 0.3),
            v(0.17, 1.12, 0.34),
            v(-0.2, 0.58, 0.31),
            v(-0.02, 0., 0.28),
        ],
        girth: [0.36, 0.235, 0.125, 0.105],
        toes: &[[0.4, 0.], [0.31, -0.15], [0.31, 0.15]],
    },
    nod: 0.5,
    coat: [92, 74, 58],
    shank: [108, 98, 86],
    horn: [196, 160, 96],
};

/// The giant moa, *Dinornis*, a hen: shaggy to the knees, its small head on a long bare neck.
const MOA: Look = Look {
    body: &[
        [-1.06, 0.98, 0.03, 0.03],
        [-0.92, 1.12, 0.17, 0.16],
        [-0.6, 1.33, 0.38, 0.34],
        [-0.2, 1.36, 0.47, 0.43],
        [0.18, 1.38, 0.44, 0.4],
        [0.46, 1.44, 0.32, 0.28],
        [0.64, 1.5, 0.18, 0.16],
        [0.72, 1.53, 0.04, 0.04],
    ],
    neck: &[
        [0.4, 1.46, 0.25],
        [0.68, 1.58, 0.155],
        [0.86, 1.8, 0.108],
        [0.92, 2.06, 0.085],
        [0.93, 2.26, 0.075],
        [0.99, 2.37, 0.08],
    ],
    head: [0.145, 0.085, 0.082],
    beak: &[
        [0.08, -0.01, 0.055, 0.058],
        [0.17, -0.025, 0.043, 0.046],
        [0.25, -0.05, 0.028, 0.032],
        [0.29, -0.075, 0.01, 0.012],
    ],
    legs: Shanks {
        joints: [
            v(-0.12, 1.26, 0.24),
            v(0.13, 0.96, 0.27),
            v(-0.16, 0.47, 0.25),
            v(-0.02, 0., 0.23),
        ],
        girth: [0.29, 0.19, 0.088, 0.075],
        toes: &[[0.34, 0.], [0.26, -0.13], [0.26, 0.13]],
    },
    nod: 0.95,
    coat: [124, 88, 58],
    shank: [140, 122, 92],
    horn: [96, 82, 66],
};

/// An elephant bird, *Aepyornis maximus* or the like: the heaviest bird known.
const ELEPHANT_BIRD: Look = Look {
    body: &[
        [-1.3, 1.2, 0.03, 0.03],
        [-1.12, 1.38, 0.19, 0.19],
        [-0.76, 1.6, 0.46, 0.42],
        [-0.28, 1.62, 0.59, 0.56],
        [0.18, 1.62, 0.56, 0.53],
        [0.52, 1.68, 0.42, 0.37],
        [0.74, 1.76, 0.24, 0.21],
        [0.84, 1.8, 0.05, 0.05],
    ],
    neck: &[
        [0.46, 1.72, 0.32],
        [0.76, 1.9, 0.2],
        [0.94, 2.2, 0.142],
        [1., 2.52, 0.112],
        [1.02, 2.78, 0.1],
        [1.09, 2.92, 0.105],
    ],
    head: [0.19, 0.115, 0.105],
    beak: &[
        [0.1, -0.01, 0.078, 0.075],
        [0.22, -0.02, 0.062, 0.058],
        [0.36, -0.035, 0.036, 0.034],
        [0.43, -0.045, 0.01, 0.01],
    ],
    legs: Shanks {
        joints: [
            v(-0.14, 1.52, 0.32),
            v(0.16, 1.14, 0.36),
            v(-0.18, 0.56, 0.32),
            v(-0.02, 0., 0.3),
        ],
        girth: [0.4, 0.26, 0.135, 0.12],
        toes: &[[0.38, 0.], [0.3, -0.16], [0.3, 0.16]],
    },
    nod: 0.85,
    coat: [112, 98, 82],
    shank: [150, 134, 108],
    horn: [170, 146, 104],
};

fn look(s: Species) -> Option<&'static Look> {
    Some(match s {
        Species::Dromornis => &THUNDERBIRD,
        Species::Moa => &MOA,
        Species::ElephantBird => &ELEPHANT_BIRD,
        _ => return None,
    })
}

/// Tail, nose, half-width and acceptable difference in ground height, for one of the great birds.
pub fn footprint(s: Species) -> Option<(f32, f32, f32, f64)> {
    let look = look(s)?;
    let half = look.body.iter().map(|r| r[3]).fold(0., f32::max);
    let beak = look.beak[look.beak.len() - 1][0];
    let nose = look.neck[look.neck.len() - 1][0] + beak;
    Some((look.body[0][0], nose, half + 0.05, 0.1))
}

/// The model of a great bird; `None` for any other fossil.
pub fn model(s: Species) -> Option<Model> {
    let look = look(s)?;
    let [mut body, mut head, mut dark, mut horn] = std::array::from_fn(|_| Builder::default());
    loft(&mut body, look.body, 0.07, 22);
    let neck: Vec<_> = look
        .neck
        .iter()
        .map(|&[x, y, r]| (v(x, y, 0.), r))
        .collect();
    tube(&mut head, &neck, 0.92);
    let skull = neck[neck.len() - 1].0;
    let [long, high, broad] = look.head;
    oval(&mut head, skull, v(long, high, broad));
    let beak: Vec<_> = (look.beak.iter())
        .map(|&[ahead, up, h, w]| [skull.x + ahead, skull.y + up, h, w])
        .collect();
    loft(&mut horn, &beak, 0.03, 16);
    for side in [-1., 1.] {
        let eye = skull + v(0.3 * long, 0.32 * high, 0.86 * broad * side);
        oval(&mut dark, eye, Vec3::splat(0.17 * high.max(0.1)));
        // The line where the beak's halves meet.
        let lip = |i: usize| {
            let [x, y, h, w] = beak[i];
            v(x, y - 0.3 * h, 0.955 * w * side)
        };
        for i in 0..beak.len() - 2 {
            dark.prism(lip(i), lip(i + 1), 0.006);
        }
        if s == Species::Dromornis {
            let shoulder = v(0.2, 1.72, 0.5 * side);
            oval(&mut body, shoulder, v(0.26, 0.15, 0.07));
        }
    }
    let pivot = neck[1].0;
    let nod = Motion::Nod(pivot, look.nod);
    let mut model = vec![
        (painted(body, look.coat), Motion::Still),
        (painted(head, look.coat), nod),
        (painted(horn, look.horn), nod),
        (painted(dark, [30, 25, 23]), nod),
    ];
    for mut leg in legs::two(&look.legs) {
        // The thigh, flat against the body under its feathers.
        let limb = *leg.limb();
        let [r, knee, ..] = look.legs.girth;
        let inward = v(0., 0., -limb.hip.z.signum());
        leg.thigh = Builder::default();
        sweep(
            &mut leg.thigh,
            &[
                (
                    limb.hip + v(0., 0.5 * r, 0.) + inward * 0.6 * r,
                    [r, 0.6 * r],
                ),
                (limb.hip + inward * 0.1 * r, [1.3 * r, 0.75 * r]),
                (limb.hip.lerp(limb.knee, 0.6), [1.05 * r, 0.66 * r]),
                (limb.knee, [1.05 * knee, 1.02 * knee]),
            ],
        );
        leg.feathered(&mut model, look.coat, look.shank, [52, 44, 38]);
    }
    Some(model)
}

pub fn skin(s: Species) -> Option<Skin> {
    // Hair-like plumage, as a kiwi's or an emu's.
    look(s).map(|_| Skin::Shag)
}
