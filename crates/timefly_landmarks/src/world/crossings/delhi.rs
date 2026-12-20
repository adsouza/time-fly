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

/// Old Yamuna Iron Bridge (1866): double-deck steel through-truss rail/road bridge.
fn old_yamuna(s: &mut Site) {
    let half = 410.;
    let deck_lo = 11.0;
    let deck_hi = 17.5;
    // Masonry river piers supporting 12 steel truss spans.
    let n = 12;
    for i in 0..=n {
        let x = -half + 2. * half * i as f32 / n as f32;
        s.block(STONE, [x, 0., 5.5, 16.0], -2., deck_lo);
    }
    // Lower road deck and upper railway deck with iron through-truss walls.
    s.block(DARK, [0., 0., 2. * half, 11.5], deck_lo, deck_lo + 1.4);
    s.block(IRON, [0., 0., 2. * half, 11.0], deck_hi, deck_hi + 1.2);
    for side in SIDES {
        let z = side * 5.8;
        s.block(IRON, [0., z, 2. * half, 0.7], deck_lo + 1.0, deck_hi + 6.5);
    }
    // Cross-portal bracing across the top chord.
    for i in 0..=n * 2 {
        let x = -half + 2. * half * i as f32 / (n * 2) as f32;
        s.block(IRON, [x, 0., 0.8, 12.2], deck_hi + 5.8, deck_hi + 6.6);
    }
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
