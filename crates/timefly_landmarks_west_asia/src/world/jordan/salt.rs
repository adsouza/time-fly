//! The Abu Jaber House at As-Salt, three storeys of yellow stone set into the hillside. `+x` runs
//! east along the street; the front looks north, toward `-z`.
use super::*;

const YELLOW: Colour = [218, 186, 124];
const TRIM: Colour = [234, 210, 160];
const DUSTY: Colour = [200, 172, 118];
const PANE: Colour = [74, 84, 92];
const SHUTTER: Colour = [70, 108, 104];
const STOREY: f32 = 4.7;
const TOP: f32 = 3. * STOREY;
/// The body of the house, and its middle bay, which stands forward.
const BODY: [f32; 4] = [0., 0.6, 43., 17.8];
const FRONT: f32 = -8.3;

pub(super) fn house(s: &mut Site) {
    let c = if s.phase == Some("house") {
        YELLOW
    } else {
        DUSTY
    };
    s.with_finish(Finish::Stone, |s| {
        s.block(c, BODY, 0., TOP);
        s.block(c, [0., FRONT - 0.4, 14., 1.6], 0., TOP);
        for i in 0..=3 {
            let y = STOREY * i as f32;
            if i > 0 {
                band(s, TRIM, y - 0.2, y + 0.15, 0.22);
            }
            if i < 3 && s.near() {
                storey(s, i, y);
            }
        }
        // The parapet, open on the roof's inside, and the lantern over the stair.
        s.room(c, [0., 0.6, 43., 17.8], 0.4, [TOP, TOP + 1.], [NONE; 4]);
        s.block(ROOF, [0., 0.6, 42., 16.8], TOP, TOP + 0.12);
        s.block(c, [0., FRONT - 0.7, 14., 0.5], TOP, TOP + 1.5);
        s.block(c, [3., 3., 6., 5.], TOP, TOP + 2.6);
        s.taper(
            CLAY_TILE,
            [3., 3., 6.6, 5.6],
            TOP + 2.6,
            TOP + 4.,
            [2., 0.2],
        );
        balconies(s);
    });
    if s.phase == Some("now") {
        // The plaza's paving and its young trees.
        s.block([196, 186, 166], [0., -10.6, 46., 3.], 0., 0.62);
        for x in [-18., -11., 11., 18.] {
            s.tree(Vec2::new(x, -11.), 0.6, 3.6);
        }
    }
}

/// A moulding round the front and sides, `out` proud of them.
fn band(s: &mut Site, c: Colour, lo: f32, hi: f32, out: f32) {
    let [x, z, l, w] = BODY;
    s.block(c, [x, z, l + 2. * out, w + 2. * out], lo, hi);
    s.block(
        c,
        [0., FRONT - 0.4 - 0.5 * out, 14. + 2. * out, 1.6 + out],
        lo,
        hi - 0.02,
    );
}

/// Shops with wide arches below, tall windows in pairs and threes above.
fn storey(s: &mut Site, i: usize, y: f32) {
    let wing = Vec3::new(0., y + 0.1, FRONT);
    let bay = Vec3::new(0., y + 0.1, FRONT - 1.2);
    for side in [-1., 1.] {
        let at = wing + Vec3::X * side * 14.2;
        if i == 0 {
            s.lights(TRIM, at, Vec2::NEG_Y, [3., 4.4], [3., 3.7]);
            s.lights(
                SHUTTER,
                at + Vec3::NEG_Z * 0.05,
                Vec2::NEG_Y,
                [3., 4.4],
                [2.4, 3.3],
            );
        } else {
            for k in [-1., 1.] {
                window(s, at + Vec3::new(k * 3.4, 1., 0.), 2.);
            }
        }
        let end = Vec3::new(side * 21.5, y + 1., 0.6);
        s.lights(TRIM, end, Vec2::X * side, [4., 4.], [1.6, 2.9]);
        let end = end + Vec3::new(side * 0.05, 0.2, 0.);
        s.lights(PANE, end, Vec2::X * side, [4., 4.], [1.1, 2.4]);
    }
    if i == 0 {
        s.lights(TRIM, bay, Vec2::NEG_Y, [1., 1.], [4., 4.1]);
        s.lights(
            SHUTTER,
            bay + Vec3::NEG_Z * 0.05,
            Vec2::NEG_Y,
            [1., 1.],
            [3., 3.5],
        );
    } else {
        window(s, bay + Vec3::Y * 0.7, 3.);
        for k in [-5., 5.] {
            window(s, bay + Vec3::new(k, 0.9, 0.), 1.);
        }
    }
}

/// `n` tall round-headed windows side by side in one carved frame.
fn window(s: &mut Site, at: Vec3, n: f32) {
    let line = arch(1.5 * n + 0.5, 3.2, false, s.steps(6, 3, 2));
    s.relief(TRIM, at, Vec2::NEG_Y, &line, 0.08);
    let low = at + Vec3::new(0., 0.1, -0.06);
    s.lights(PANE, low, Vec2::NEG_Y, [n, 1.4], [1.05, 2.3]);
}

fn balconies(s: &mut Site) {
    for y in [STOREY, 2. * STOREY] {
        let z = FRONT - 1.9;
        s.block(TRIM, [0., z, 6.6, 1.5], y + 0.2, y + 0.45);
        for x in [-2.8, 2.8] {
            s.taper(TRIM, [x, z + 0.3, 0.4, 0.9], y - 0.55, y + 0.2, [0.4, 0.9]);
        }
        if s.near() {
            for (x, l, w) in [(0., 6.4, 0.08), (-3.2, 0.08, 1.3), (3.2, 0.08, 1.3)] {
                let v = if w < 0.1 { z - 0.68 } else { z };
                s.block(DARK, [x, v, l, w], y + 1.35, y + 1.43);
            }
            for i in 0..s.steps(17, 9, 0) {
                let x = -3.2 + 6.4 * i as f32 / (s.steps(17, 9, 2) - 1) as f32;
                s.block(DARK, [x, z - 0.68, 0.05, 0.05], y + 0.45, y + 1.35);
            }
        }
    }
}
