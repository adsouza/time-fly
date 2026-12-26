//! The head of the Creutz shaft beside Falun's Great Pit: the tower over 208 m of shaft (1852), the
//! house of the water wheel that pumped it (1845) and the house of the wheel that wound its ropes
//! (1855), all of timber in the red paint the mine itself gave Sweden.
//!
//! Local `+x` is east and `+z` south. The plans are the mapped ones and the wheel is nearly 15 m
//! across; no heights were found, and those here are the builder's.
use super::*;

pub(super) const ID: &str = "falun-creutz";

const FALU: Colour = [138, 44, 36];
const BLACK: Colour = [42, 38, 38];
const PLANK: Colour = [110, 98, 86];
const WALLING: Colour = [128, 118, 110];
const ROPE: Colour = [70, 62, 54];
const PALE_TRIM: Colour = [222, 214, 196];

/// Where the shaft's tower, the pump wheel's house and the winding house stand: `[x, z, l, w]`.
const TOWER: [f32; 4] = [-18., -55., 13., 13.];
const PUMP: [f32; 4] = [14., -58., 17., 4.6];
const WINDING: [f32; 4] = [18., 64., 17., 8.];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    tower(s);
    // The wheel's tall narrow house, on dry-laid stone.
    house(s, PUMP, [2.2, 12.], 3.);
    house(s, WINDING, [0.8, 7.], 4.2);
    gallery(s);
    ropes(s);
    Some(())
}

/// A red timber house on a stone foot `sill` high, its walls up to `eaves` and its gable roof
/// `rise` above them.
fn house(s: &mut Site, [x, z, l, w]: [f32; 4], [sill, eaves]: [f32; 2], rise: f32) {
    s.block(WALLING, [x, z, l + 0.5, w + 0.5], -1., sill);
    s.block(FALU, [x, z, l, w], sill, eaves);
    gable(s, [x, z, l, w], eaves, rise);
    if !s.near() {
        return;
    }
    // White boards at the corners, and black shutters.
    for (dx, dz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let at = [x + dx * l / 2., z + dz * w / 2., 0.4, 0.4];
        s.block(PALE_TRIM, at, sill, eaves);
    }
    let n = (l / 4.5) as usize;
    for k in 0..n {
        let x = x - l / 2. + l * (k as f32 + 0.5) / n as f32;
        s.block(BLACK, [x, z, 1.1, w + 0.16], sill + 1.2, sill + 2.8);
    }
}

/// A gable roof of planks, its ridge along x.
fn gable(s: &mut Site, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
    let (a, b) = (x - l / 2. - 0.5, x + l / 2. + 0.5);
    let half = w / 2. + 0.6;
    let foot = eaves - 0.3;
    let at = |x: f32, dz: f32, y: f32| Vec3::new(x, y, z + dz);
    for side in [-1., 1.] {
        let slope = [
            at(a, side * half, foot),
            at(b, side * half, foot),
            at(b, 0., eaves + rise),
            at(a, 0., eaves + rise),
        ];
        let out = Vec3::new(0., half, side * rise);
        face(s.m.part(PLANK), &slope, out);
        face(s.m.part(BLACK), &slope.map(|p| p - Vec3::Y * 0.2), -out);
    }
    for (end, out) in [(x - l / 2., Vec3::NEG_X), (x + l / 2., Vec3::X)] {
        let gable = [
            at(end, -w / 2., eaves),
            at(end, w / 2., eaves),
            at(end, 0., eaves + rise),
        ];
        face(s.m.part(FALU), &gable, out);
    }
    for k in 0..4 {
        let t = (k as f32 + 0.5) / 4.;
        s.m.collide(
            Vec3::new(x, eaves + rise * t, z),
            Vec3::new(l + 1., rise / 4., 2. * half * (1. - t)),
        );
    }
}

/// The tower over the shaft: boarded walls leaning in, black hatches, and a saddle roof over the
/// wheels the ropes ran on.
fn tower(s: &mut Site) {
    let [x, z, l, w] = TOWER;
    s.block(WALLING, [x, z, l + 0.6, w + 0.6], -1., 1.4);
    s.taper(FALU, TOWER, 1.4, 14., [9.4, 9.4]);
    s.block(FALU, [x, z, 9.4, 9.4], 14., 19.);
    gable(s, [x, z, 9.4, 9.4], 19., 4.4);
    // The rope hatch looks at the winding house, to the south.
    s.block(BLACK, [x, z + 4.7, 4.4, 0.24], 15.2, 18.2);
    s.block(BLACK, [x - 4.7, z, 0.24, 2.4], 15.4, 17.8);
    s.block(BLACK, [x + 4.7, z, 0.24, 2.4], 15.4, 17.8);
    if s.near() {
        for side in [-1., 1.] {
            s.block(BLACK, [x + side * 6.1, z, 0.5, 3.2], 1.4, 4.6);
            s.block(BLACK, [x, z + side * 6.1, 3.2, 0.5], 1.4, 4.6);
        }
    }
}

/// The covered way of the pump rods, from the wheel to the shaft.
fn gallery(s: &mut Site) {
    let (from, to) = (TOWER[0] + 5.6, PUMP[0] - PUMP[2] / 2.);
    let at = [0.5 * (from + to), -58., to - from, 2.4];
    s.block(FALU, at, 3., 5.6);
    gable(s, at, 5.6, 1.2);
    for k in 0..4 {
        let x = from + (to - from) * (k as f32 + 0.5) / 4.;
        s.block(PLANK, [x, -58., 0.4, 2.2], -1., 3.);
    }
}

/// The two winding ropes, on posts, from the winding house up to the tower.
fn ropes(s: &mut Site) {
    let [x, z, ..] = TOWER;
    for dx in [-1.2, 1.2] {
        let head = Vec3::new(x + dx, 16.8, z + 4.8);
        let foot = Vec3::new(WINDING[0] - 4. + dx, 5.8, WINDING[1] - 4.);
        wire(s.m.part(ROPE), head, foot, 0.06);
    }
    if s.near() {
        for t in [0.3f32, 0.62] {
            let p = Vec3::new(x, 16.8, z + 4.8)
                .lerp(Vec3::new(WINDING[0] - 4., 5.8, WINDING[1] - 4.), t);
            for dx in [-2., 2.] {
                let head = p + Vec3::X * dx;
                s.beam(PLANK, head.with_y(-1.), head, 0.18);
            }
            s.beam(PLANK, p - Vec3::X * 2.2, p + Vec3::X * 2.2, 0.16);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tower_stands_over_the_houses_on_the_pad() {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = super::super::build(ID, None, None, lod).expect("the shaft head");
            let top = |near: [f32; 4]| {
                m.triangles()
                    .flatten()
                    .filter(|p| (p.x - near[0]).abs() < 10. && (p.z - near[1]).abs() < 6.)
                    .map(|p| p.y)
                    .fold(0., f32::max)
            };
            assert!(top(TOWER) > top(PUMP) + 5. && top(PUMP) > top(WINDING) + 2.);
            let mut all = m.triangles().flatten();
            assert!(all.all(|p| p.x.abs() < 31.5 && p.z.abs() < 75.5));
        }
    }
}
