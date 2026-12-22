//! Delhi Yamuna river crossings: Old Yamuna Iron Bridge (1866) and
//! Signature Bridge inclined bow-pylon cable-stayed bridge (2018).
use super::*;

const STEEL_WHITE: Colour = [226, 230, 234];

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "old-yamuna" => old_yamuna(s),
        "signature-bridge" => signature_bridge(s),
        _ => return None,
    }
    Some(())
}

/// Half the Old Yamuna Bridge's length: 2,640 ft of ironwork in twelve spans.
const OLD_HALF: f32 = 402.3;
/// Its road, through the girders, and its railway, over them (m above the river).
const OLD_DECKS: [f32; 2] = [8., 14.];

/// Old Yamuna Bridge (1866): twelve spans of lattice girders on masonry piers, the road running
/// between the girders and two tracks on top of them.
fn old_yamuna(s: &mut Site) {
    let [road, rail] = OLD_DECKS;
    let len = 2. * OLD_HALF;
    let span = len / 12.;
    for i in 1..12 {
        let x = -OLD_HALF + span * i as f32;
        s.taper(STONE, [x, 0., 6., 17.], -4., road - 1.2, [4.6, 14.]);
    }
    for side in SIDES {
        let x = side * (OLD_HALF + 10.);
        s.block(STONE, [x, 0., 26., 13.], -4., rail - 0.8);
    }
    s.block(DARK, [0., 0., len, 9.4], road - 0.5, road);
    s.block(IRON, [0., 0., len + 46., 11.6], rail - 0.8, rail);
    for z in [-5.2, 5.2] {
        for k in 0..12 {
            let a = -OLD_HALF + span * k as f32;
            lattice(s, [a, a + span], z, [road - 1.2, rail - 0.7]);
        }
        if s.near() {
            s.block(
                IRON,
                [0., z * 1.1, len + 46., 0.12],
                rail + 0.9,
                rail + 1.05,
            );
        }
    }
}

/// One lattice girder: its two booms, its end posts and its crossed bars.
fn lattice(s: &mut Site, [a, b]: [f32; 2], z: f32, [lo, hi]: [f32; 2]) {
    let mid = 0.5 * (a + b);
    for y in [lo, hi] {
        s.block(IRON, [mid, z, b - a, 0.7], y - 0.3, y + 0.3);
    }
    let n = s.steps(12, 6, 3);
    let at = |k: usize, y: f32| Vec3::new(a + (b - a) * k as f32 / n as f32, y, z);
    for k in 0..n {
        s.rod(IRON, at(k, lo), at(k + 1, hi), 0.22);
        s.rod(IRON, at(k, hi), at(k + 1, lo), 0.22);
    }
    for k in [0, n] {
        s.rod(IRON, at(k, lo), at(k, hi), 0.4);
    }
    let size = Vec3::new(b - a, hi - lo, 0.6);
    s.m.collide(Vec3::new(mid, 0.5 * (lo + hi), z), size);
}

/// Signature Bridge (2018): 154 m asymmetric inclined steel pylon cable-stayed bridge.
fn signature_bridge(s: &mut Site) {
    let half = 340.;
    let deck_y = 14.0;
    // Main concrete/steel box-girder road deck.
    s.block(DARK, [0., 0., 2. * half, 32.0], deck_y, deck_y + 2.2);
    for x in [-half + 20., -130., 160., half - 20.] {
        s.block(STONE, [x, 0., 8.0, 28.0], -2., deck_y);
    }
    // Iconic twin inclined bow-shaped white steel pylon leaning over the main span (154 m).
    let base_x = -125.;
    let top_x = -18.;
    let top_y = 154.0;
    for side in SIDES {
        let z = side * 14.5;
        let a = Vec3::new(base_x, -2., z);
        let end = Vec3::new(top_x, top_y - 2.0, z * 0.45);
        wire(s.m.part(STEEL_WHITE), a, end, 3.6);
    }
    // Upper viewing-gallery box connecting the inclined pylon legs.
    s.block(STEEL_WHITE, [top_x, 0., 12., 16.], top_y - 12., top_y);
    // Fan of 15 stay cables sweeping east across the main span.
    let cables = 15;
    for i in 0..cables {
        let t = i as f32 / (cables - 1) as f32;
        let anchor_x = -20. + 250. * t;
        let py = top_y - 8. - 14. * t;
        for side in SIDES {
            let pz = side * (6.5 + 3.0 * t);
            let dz = side * 15.0;
            wire(
                s.m.part(METAL),
                Vec3::new(top_x, py, pz),
                Vec3::new(anchor_x, deck_y + 2.2, dz),
                0.35,
            );
        }
    }
}
