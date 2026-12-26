//! Portraits of the four presidents of Mount Rushmore, carved ([`crate::sculpt`]) feature by
//! feature: Washington's square jaw and rolled hair, Jefferson's lifted chin, Roosevelt's
//! moustache and pince-nez, Lincoln's hollow cheeks and beard. The Lincoln Memorial's statue
//! wears the same Lincoln.
//!
//! A head stands in its own units: the chin at the origin's height, the crown at 1, `+z` out of
//! the face, `+x` to its left ear (the viewer's right), the ears near `z = 0`.

use std::f32::consts::PI;

use crate::prelude::*;
use std::sync::OnceLock;

use crate::models::Lod;
use crate::sculpt::{Carving, carve, egg, limb, melt, surface};
pub(crate) use timefly_core::landmarks::params::monuments::President;

/// The box a head fills, hair and neck and all.
pub(crate) const LOW: Vec3 = Vec3::new(-0.5, -0.32, -0.45);
pub(crate) const HIGH: Vec3 = Vec3::new(0.5, 1.12, 0.66);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What sets one face apart from another, as offsets from an even one.
pub(crate) struct Features {
    /// Half the breadth of the cheekbones and of the jaw.
    pub(crate) cheek: f32,
    pub(crate) jaw: f32,
    /// How far the chin and the brow stand out, and how deep the cheeks fall in.
    pub(crate) chin: f32,
    pub(crate) brow: f32,
    pub(crate) hollow: f32,
    /// The nose's half-breadth, reach and the height of its tip; how high its bridge arches.
    pub(crate) nose: [f32; 3],
    pub(crate) arch: f32,
    /// Half the mouth's breadth, and the lips' thickness.
    pub(crate) mouth: [f32; 2],
    /// How open the eyes are.
    pub(crate) lids: f32,
}

/// What makes `who` who he is.
fn features(who: President) -> Features {
    match who {
        President::Washington => Features {
            cheek: 0.31,
            jaw: 0.25,
            chin: 0.02,
            brow: 0.006,
            hollow: 0.35,
            nose: [0.05, 0.545, 0.31],
            arch: 0.022,
            mouth: [0.115, 0.013],
            lids: 0.041,
        },
        President::Jefferson => Features {
            cheek: 0.285,
            jaw: 0.215,
            chin: 0.025,
            brow: -0.004,
            hollow: 0.25,
            nose: [0.04, 0.535, 0.335],
            arch: 0.0,
            mouth: [0.095, 0.016],
            lids: 0.044,
        },
        President::Roosevelt => Features {
            cheek: 0.325,
            jaw: 0.262,
            chin: 0.012,
            brow: 0.01,
            hollow: 0.0,
            nose: [0.052, 0.53, 0.325],
            arch: 0.004,
            mouth: [0.1, 0.014],
            lids: 0.036,
        },
        President::Lincoln => Features {
            cheek: 0.3,
            jaw: 0.215,
            chin: 0.015,
            brow: 0.022,
            hollow: 1.0,
            nose: [0.054, 0.545, 0.315],
            arch: 0.012,
            mouth: [0.112, 0.017],
            lids: 0.038,
        },
    }
}

/// The head without its hair.
pub(crate) fn face(p: Vec3, f: &Features) -> f32 {
    let side = v(p.x.abs(), p.y, p.z);
    let skull = egg(p, v(0.0, 0.62, 0.0), v(f.cheek + 0.015, 0.37, 0.42));
    let forehead = egg(p, v(0.0, 0.68, 0.2), v(0.26, 0.24, 0.215));
    let middle = egg(p, v(0.0, 0.38, 0.13), v(f.cheek - 0.03, 0.32, 0.265));
    let muzzle = egg(p, v(0.0, 0.2, 0.25), v(0.18, 0.18, 0.17));
    let chin = egg(p, v(0.0, 0.065, 0.31 + f.chin), v(0.105, 0.075, 0.1));
    let jaw = limb(
        side,
        v(f.jaw - 0.05, 0.205, 0.02),
        v(0.07, 0.065, 0.3 + 0.5 * f.chin),
        [0.08, 0.065],
    );
    let bone = egg(side, v(f.cheek - 0.1, 0.405, 0.24), v(0.1, 0.075, 0.12));
    let mut d = melt(melt(skull, forehead, 0.12), middle, 0.12);
    d = melt(
        melt(d, melt(muzzle, chin, 0.07), 0.1),
        melt(jaw, bone, 0.08),
        0.1,
    );
    let full = 1.0 - f.hollow;
    let cheek = egg(side, v(0.165, 0.27, 0.2), v(0.115, 0.17, 0.155));
    d = melt(d, cheek + 0.05 * f.hollow, 0.08);
    let hollow = egg(side, v(0.265, 0.215, 0.28), v(0.075, 0.12, 0.1));
    d = carve(d, hollow + 0.06 * full, 0.09);
    let temple = egg(side, v(0.33, 0.6, 0.26), v(0.06, 0.11, 0.1));
    d = carve(d, temple, 0.08);
    d = eyes(d, side, f);
    d = nose(d, p, f);
    d = mouth(d, side, f);
    let ear = egg(side, v(f.cheek + 0.02, 0.4, -0.02), v(0.035, 0.115, 0.07));
    let bowl = egg(side, v(f.cheek + 0.055, 0.415, 0.0), v(0.03, 0.07, 0.035));
    d = melt(d, carve(ear, bowl, 0.02), 0.02);
    let neck = limb(p, v(0.0, 0.12, -0.05), v(0.0, -0.4, -0.12), [0.2, 0.22]);
    melt(d, neck, 0.06)
}

/// Sockets, eyeballs with their pupils cut in, lids, and the brows over them.
fn eyes(d: f32, side: Vec3, f: &Features) -> f32 {
    let socket = egg(side, v(0.13, 0.498, 0.43), v(0.092, 0.062, 0.09));
    let d = carve(d, socket, 0.035);
    let ball = egg(side, v(0.13, 0.495, 0.312), v(0.07, 0.058, 0.062));
    // An iris cut in, with a spur of stone left standing in it to catch the light.
    let iris = egg(side, v(0.128, 0.5, 0.385), v(0.026, 0.028, 0.03));
    let spur = egg(side, v(0.128, 0.507, 0.36), v(0.009, 0.009, 0.012));
    let ball = carve(ball, iris, 0.006).min(spur);
    let lid = |mid: f32, r: f32| {
        let [a, b, c] = [
            v(0.064, 0.488, 0.352),
            v(0.13, mid, 0.374),
            v(0.2, 0.484, 0.3175),
        ];
        limb(side, a, b, [r, r]).min(limb(side, b, c, [r, 0.8 * r]))
    };
    let lids = lid(0.495 + f.lids, 0.0135).min(lid(0.492 - 0.75 * f.lids, 0.0095));
    let z = 0.392 + f.brow;
    let brow = limb(
        side,
        v(0.045, 0.562, z),
        v(0.135, 0.585, z - 0.008),
        [0.026, 0.028],
    )
    .min(limb(
        side,
        v(0.135, 0.585, z - 0.008),
        v(0.235, 0.555, z - 0.1),
        [0.028, 0.02],
    ));
    melt(d.min(ball), brow, 0.045).min(lids)
}

fn nose(d: f32, p: Vec3, f: &Features) -> f32 {
    let [half, reach, tip] = f.nose;
    let side = v(p.x.abs(), p.y, p.z);
    let (root, end) = (v(0.0, 0.545, 0.385), v(0.0, tip + 0.02, reach - 0.045));
    let mid = root.lerp(end, 0.45) + Vec3::Z * f.arch;
    let r = 0.62 * half;
    let bridge = limb(p, root, mid, [0.8 * r, r]).min(limb(p, mid, end, [r, 1.1 * r]));
    let ball = egg(p, v(0.0, tip, reach - 0.045), v(0.85 * half, 0.038, 0.045));
    let wing = egg(
        side,
        v(0.9 * half, tip - 0.018, 0.435),
        v(0.026, 0.028, 0.045),
    );
    // The nose's sides slope down to the cheeks.
    let flank = egg(p, v(0.0, 0.41, 0.375), v(0.95 * half, 0.16, 0.085));
    let nose = melt(melt(bridge, flank, 0.02), melt(ball, wing, 0.022), 0.03);
    let nostril = egg(
        side,
        v(0.55 * half, tip - 0.042, 0.465),
        v(0.014, 0.015, 0.024),
    );
    carve(melt(d, nose, 0.03), nostril, 0.008)
}

fn mouth(d: f32, side: Vec3, f: &Features) -> f32 {
    let [half, lip] = f.mouth;
    let fold = limb(
        side,
        v(0.075, 0.3, 0.435),
        v(half + 0.035, 0.16, 0.385),
        [0.007, 0.011],
    );
    let d = carve(d, fold, 0.025);
    let upper = limb(
        side,
        v(0.0, 0.207, 0.42),
        v(half, 0.19, 0.372),
        [lip, 0.4 * lip],
    );
    let lower = limb(
        side,
        v(0.0, 0.168, 0.414),
        v(0.85 * half, 0.18, 0.375),
        [1.25 * lip, 0.5 * lip],
    );
    let d = melt(melt(d, upper, 0.02), lower, 0.02);
    let part = limb(
        side,
        v(0.0, 0.1885, 0.44),
        v(half, 0.187, 0.39),
        [0.007, 0.005],
    );
    let under = egg(side, v(0.0, 0.128, 0.435), v(0.075, 0.018, 0.03));
    carve(carve(d, part, 0.01), under, 0.03)
}

/// Locks: broad ridges with narrow valleys between, `t` radians across them, 0 to 1.
pub(crate) fn locks(t: f32) -> f32 {
    ((0.5 * t).sin().powi(2) + 0.02).powf(0.4)
}

/// The angle round the brow from the crown, which hair combed back runs along.
pub(crate) fn comb(p: Vec3) -> f32 {
    (p.x.abs() + 0.02).atan2((p.y - 0.42).max(0.01))
}

/// The hair as a shell of `radii` over the skull, cut into `waves`, kept off the face below the
/// hairline.
fn cap(p: Vec3, radii: Vec3, hairline: f32, waves: f32) -> f32 {
    let mass = egg(p, v(0.0, 0.62, -0.04), radii) - waves;
    // The face's opening: up to the hairline, round to the temples.
    let bare = egg(p, v(0.0, hairline - 0.46, 0.42), v(0.275, 0.46, 0.34));
    carve(mass, bare, 0.03).max(0.18 - p.y)
}

/// Washington: hair combed back from a high brow and rolled over the ears.
fn washington(p: Vec3, d: f32) -> f32 {
    let side = v(p.x.abs(), p.y, p.z);
    let waves = 0.03 * locks(26.0 * comb(p) + 1.4 * (13.0 * p.z).sin());
    let hair = cap(p, v(0.37, 0.41, 0.47), 0.88, waves);
    let mut d = melt(d, hair, 0.012);
    for (y, r) in [(0.5, 0.075), (0.37, 0.08), (0.24, 0.075)] {
        let roll = limb(side, v(0.355, y, 0.08), v(0.32, y - 0.03, -0.22), [r, r]);
        let turns = 0.016 * locks(60.0 * (p.z + 0.6 * p.y));
        d = melt(d, roll - turns, 0.02);
    }
    let queue = egg(p, v(0.0, 0.1, -0.3), v(0.22, 0.35, 0.14));
    d.min(queue)
}

/// Jefferson: thick hair swept from a parting, waving down over the ears.
fn jefferson(p: Vec3, d: f32) -> f32 {
    let side = v(p.x.abs(), p.y, p.z);
    let sweep = 22.0 * comb(p) + 9.0 * p.z + 1.8 * (14.0 * p.z + 4.0 * p.x).sin();
    let hair = cap(p, v(0.375, 0.42, 0.475), 0.84, 0.034 * locks(sweep));
    let lock = limb(
        side,
        v(0.33, 0.56, 0.12),
        v(0.33, 0.2, -0.05),
        [0.075, 0.085],
    );
    let lock = lock - 0.028 * locks(44.0 * p.z + 13.0 * p.y + 1.6 * (15.0 * p.y).sin());
    let fringe = limb(side, v(0.03, 0.9, 0.3), v(0.27, 0.72, 0.2), [0.05, 0.065]);
    let nape = egg(p, v(0.0, 0.18, -0.26), v(0.27, 0.3, 0.17));
    let fringe = fringe - 0.022 * locks(sweep);
    melt(melt(d, hair, 0.012), fringe, 0.02).min(melt(lock, nape, 0.05))
}

/// Roosevelt: short hair, a heavy moustache, and the pince-nez, cut as a ridge under each eye
/// and a bridge across the nose, as Borglum hinted at them.
fn roosevelt(p: Vec3, d: f32) -> f32 {
    let side = v(p.x.abs(), p.y, p.z);
    let hair = cap(
        p,
        v(0.36, 0.4, 0.46),
        0.87,
        0.026 * locks(26.0 * comb(p - v(0.13, 0.0, 0.0)) + 5.0 * p.z),
    );
    let hair = hair.max(0.42 - p.y);
    let mut d = melt(d, hair, 0.012);
    let brush = limb(
        side,
        v(0.0, 0.243, 0.44),
        v(0.105, 0.215, 0.405),
        [0.034, 0.034],
    )
    .min(limb(
        side,
        v(0.105, 0.215, 0.405),
        v(0.165, 0.165, 0.345),
        [0.034, 0.015],
    ));
    let bristles = 0.009 * locks(130.0 * side.x + 25.0 * p.y);
    d = melt(d, brush - bristles, 0.012);
    // Rims: from the bridge out under the eye and up its far side.
    let ring = |a: f32| {
        let (s, c) = a.sin_cos();
        v(
            0.138 + 0.088 * c,
            0.49 + 0.074 * s,
            0.418 - 0.045 * (1.0 + c),
        )
    };
    for k in 0..8 {
        let [a, b] = [k, k + 1].map(|k| ring(PI * (0.95 + 1.15 * k as f32 / 8.0)));
        d = d.min(limb(side, a, b, [0.012, 0.012]));
    }
    let bridge = limb(
        side,
        v(0.0, 0.52, 0.452),
        v(0.055, 0.5, 0.416),
        [0.013, 0.012],
    );
    let jowl = egg(side, v(0.17, 0.17, 0.2), v(0.1, 0.12, 0.13));
    melt(d, jowl, 0.06).min(bridge)
}

/// Lincoln: tousled hair parted on his left, a beard along the jaw and the lip shaved.
fn lincoln(p: Vec3, d: f32) -> f32 {
    let side = v(p.x.abs(), p.y, p.z);
    let parting = p.x - 0.14;
    let tousle =
        20.0 * comb(p - v(0.14, 0.0, 0.0)) + 7.0 * p.z + 1.6 * (17.0 * p.z + 9.0 * p.x).sin();
    let hair = cap(p, v(0.375, 0.425, 0.47), 0.85, 0.036 * locks(tousle));
    let groove = egg(p, v(0.14, 1.03, 0.1), v(0.012, 0.08, 0.3));
    let hair = carve(hair, groove, 0.03);
    let quiff = limb(p, v(0.1, 0.94, 0.26), v(-0.22, 0.84, 0.22), [0.06, 0.08])
        - 0.03 * locks(38.0 * parting - 26.0 * p.y);
    let tuft = limb(
        side,
        v(0.32, 0.68, 0.08),
        v(0.34, 0.47, -0.04),
        [0.065, 0.06],
    ) - 0.028 * locks(40.0 * p.y + 22.0 * p.z);
    let mut d = melt(melt(d, melt(hair, quiff, 0.05), 0.012), tuft, 0.03);
    // The beard: down the jaw from the ears, full under the lip, none above it.
    let curl = 0.017 * locks(75.0 * side.x + 40.0 * (p.y + 0.4 * p.z) + 1.5 * (40.0 * p.y).sin());
    let along_jaw = limb(
        side,
        v(0.3, 0.33, 0.06),
        v(0.235, 0.12, 0.17),
        [0.035, 0.06],
    )
    .min(limb(
        side,
        v(0.235, 0.12, 0.17),
        v(0.08, 0.03, 0.34),
        [0.06, 0.075],
    ));
    let tip = egg(p, v(0.0, 0.02, 0.35), v(0.125, 0.105, 0.1));
    let beard = melt(along_jaw, tip, 0.05) - curl;
    let shaved = egg(p, v(0.0, 0.215, 0.44), v(0.15, 0.09, 0.12));
    d = melt(d, carve(beard, shaved, 0.02), 0.012);
    let mole = egg(p, v(-0.13, 0.275, 0.385), Vec3::splat(0.014));
    melt(d, mole, 0.006)
}

/// How far `p` is from the carving of `who`'s head.
pub(crate) fn portrait(who: President, p: Vec3) -> f32 {
    // Well clear of it, the distance to a ball round it will do.
    let far = p.distance(v(0.0, 0.42, 0.05)) - 0.85;
    if far > 0.15 {
        return far;
    }
    let d = face(p, &features(who));
    match who {
        President::Washington => washington(p, d),
        President::Jefferson => jefferson(p, d),
        President::Roosevelt => roosevelt(p, d),
        President::Lincoln => lincoln(p, d),
    }
}

/// `who`'s head carved at `lod`, in its own units: `whole`, or with its back left in the rock.
pub(crate) fn carved(who: President, lod: Lod, whole: bool) -> &'static Carving {
    static KEPT: [[OnceLock<Carving>; 6]; 4] = [const { [const { OnceLock::new() }; 6] }; 4];
    let (slot, cell) = match lod {
        Lod::Full => (0, 0.022),
        Lod::Mid => (1, 0.055),
        Lod::Far => (2, 0.11),
    };
    let (slot, low) = if whole {
        (slot + 3, LOW)
    } else {
        (slot, LOW.with_z(-0.12))
    };
    KEPT[who as usize][slot].get_or_init(|| surface(|p| portrait(who, p), low, HIGH, cell))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_president_has_a_face_of_their_own() {
        let on = |who, x: f32, y: f32| {
            // How far out the carving reaches at (x, y).
            (0..240)
                .map(|k| 0.7 - 0.005 * k as f32)
                .find(|&z| portrait(who, v(x, y, z)) < 0.0)
                .unwrap_or(-1.0)
        };
        use President::*;
        for who in [Washington, Jefferson, Roosevelt, Lincoln] {
            // The nose stands out past the brow, the lips and the chin; the eyes lie in.
            let nose = on(who, 0.0, features(who).nose[2]);
            for y in [0.05, 0.19, 0.62] {
                assert!(nose > on(who, 0.0, y) + 0.05, "{who:?} {y}");
            }
            assert!(on(who, 0.13, 0.5) < on(who, 0.13, 0.585), "{who:?}");
            assert!(portrait(who, v(0.0, 0.5, 0.0)) < 0.0);
            assert!(portrait(who, v(0.0, 1.2, 0.0)) > 0.0);
        }
        // Lincoln's beard and Roosevelt's moustache.
        assert!(on(Lincoln, 0.0, -0.03) > on(Washington, 0.0, -0.03) + 0.05);
        assert!(on(Roosevelt, 0.1, 0.22) > on(Jefferson, 0.1, 0.22) + 0.02);
    }
}
