//! The Bauhaus at Dessau, a school for making things, in a building made of the new things: steel, glass and
//! flat roofs. `-x` and `-z` is the workshop wing, over the street the school's; `+x` the students' house.
use super::*;

const STEEL: Colour = [60, 64, 68];
const GLASS: Colour = [118, 142, 154];
const PLINTH: Colour = [98, 96, 96];
const RED: Colour = [198, 66, 46];
const TOP: f32 = 15.4;

pub(super) fn school(s: &mut Site) {
    let phase = s.phase;
    s.with_finish(Finish::Matte, |s| {
        workshops(s, phase);
        classes(s);
        bridge(s);
        hall(s);
        studios(s);
    });
    s.block(COBBLES, [-10., -20., 60., 9.], 0., LOW);
}

/// A white box with a flat roof behind a low rail.
fn white(s: &mut Site, plan: [f32; 4], lo: f32, hi: f32) {
    let [x, z, l, w] = plan;
    s.block(WHITE, plan, lo, hi);
    s.block(PLINTH, [x, z, l - 0.8, w - 0.8], hi - 0.1, hi + 0.06);
    s.block(STEEL, [x, z, l + 0.1, w + 0.1], hi - 0.2, hi + 0.12);
}

/// Three floors behind one sheet of glass, 1926. It broke in the raid of March 1945, was bricked up with
/// small windows, and came back in 1976.
fn workshops(s: &mut Site, phase: Option<&str>) {
    let plan = [-14., 22., 16., 52.];
    let [x, z, l, w] = plan;
    s.block(PLINTH, [x, z, l - 1.6, w - 1.6], 0., 2.4);
    match phase {
        Some("ruined") => {
            s.block(SOOT, plan, 2.4, 11.);
            burnt(s, WHITE, plan, 11.);
            bones(s, plan);
        }
        Some("patched") => {
            white(s, plan, 2.4, TOP);
            s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
                windows(
                    s,
                    [0., 0., w, l],
                    &[[3.8, 1.9], [8., 1.9], [12., 1.9]],
                    13,
                    2.4,
                );
            });
        }
        _ => {
            s.block(GLASS, plan, 2.4, TOP - 1.);
            white(s, [x, z, l + 0.3, w + 0.3], TOP - 1., TOP);
            s.block(WHITE, [x, z, l + 0.3, w + 0.3], 2., 2.6);
            bars(s, plan);
        }
    }
    // The name down the end wall, in letters without capitals.
    let end = Vec3::new(x - 5., 4., z + 0.5 * w + 1.);
    s.block(
        WHITE,
        [x - 4.5, z + 0.5 * w + 0.5, 7., 1.],
        2.,
        if phase == Some("ruined") { 12. } else { TOP },
    );
    if s.near() && phase != Some("ruined") {
        for i in 0..7 {
            let at = end + Vec3::Y * (9.2 - 1.45 * i as f32);
            s.square_pane(STEEL, at, Vec2::Y, [1., 0.24]);
            s.square_pane(STEEL, at + Vec3::new(-0.38, 0., 0.), Vec2::Y, [0.24, 1.05]);
            if i % 2 == 0 {
                s.square_pane(STEEL, at + Vec3::new(0.38, 0., 0.), Vec2::Y, [0.24, 1.05]);
            }
        }
    }
    s.block(RED, [x + 8.4, z - 24., 1., 3.], LOW, 3.2);
}

fn bars(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    if !s.near() {
        return;
    }
    let n = s.steps(34, 17, 1);
    for side in [-1., 1.] {
        let out = Vec2::new(side, 0.);
        let face = x + side * 0.5 * l;
        for u in bays(w, n) {
            s.square_pane(STEEL, Vec3::new(face, 2.6, z + u), out, [0.1, TOP - 3.6]);
        }
        for i in 0..s.steps(9, 5, 0) {
            let y = 3. + (TOP - 4.4) * i as f32 / s.steps(8, 4, 1) as f32;
            s.square_pane(STEEL, Vec3::new(face + side * 0.03, y, z), out, [w, 0.12]);
        }
        // The floors and posts show through the glass.
        for y in [6.4, 10.6] {
            s.square_pane([150, 164, 170], Vec3::new(face, y, z), out, [w, 0.5]);
        }
    }
    for u in bays(l, 10) {
        for side in [-1., 1.] {
            let at = Vec3::new(x + u, 2.6, z + side * 0.5 * w);
            s.square_pane(STEEL, at, Vec2::new(0., side), [0.1, TOP - 3.6]);
        }
    }
}

/// Bent frames and posts that stand up out of what burned.
fn bones(s: &mut Site, [x, z, _, w]: [f32; 4]) {
    for (i, u) in bays(w, s.steps(11, 8, 5)).enumerate() {
        for side in [-1., 1.] {
            let foot = Vec3::new(x + side * 7.6, 11., z + u);
            let lean = Vec3::new(side * 0.4 * (i % 3) as f32, 2. + (i % 4) as f32, 0.6);
            s.beam(STEEL, foot, foot + lean, 0.14);
        }
    }
    s.strewn(WHITE, [x - 12., z, 7., 40.], 0., s.steps(18, 12, 6), 1.);
}

/// Long rows of windows for the town's trade school, over the street.
fn classes(s: &mut Site) {
    let plan = [-10., -45., 38., 17.];
    white(s, plan, 0., 13.6);
    s.block(PLINTH, [-10., -45., 38.1, 17.1], 0., 1.4);
    for side in [-1., 1.] {
        for y in [2.2, 6., 9.8] {
            let at = Vec3::new(-10., y, -45. + side * 8.5);
            band(s, at, Vec2::new(0., side), [35., 2.1]);
        }
    }
}

/// A band of windows from one end of a wall to the other.
fn band(s: &mut Site, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
    s.square_pane(PANE, at, out, [wide, high]);
    if s.near() {
        for u in bays(wide, (wide / 2.4) as usize) {
            let p = at + point(out.perp() * u + out * 0.03, 0.);
            s.square_pane(WHITE, p, out, [0.14, high]);
        }
    }
}

/// The director's room was here, over the road, between the two schools.
fn bridge(s: &mut Site) {
    let x = 4.5;
    white(s, [x, -20.5, 9., 32.], 4.6, 12.4);
    for z in [-31., -23., -16., -8.] {
        for side in [-3.1, 3.1] {
            s.block(STEEL, [x + side, z, 0.6, 0.6], 0., 4.7);
        }
    }
    for side in [-1., 1.] {
        for y in [5.8, 9.2] {
            let at = Vec3::new(x + side * 4.5, y, -20.5);
            band(s, at, Vec2::new(side, 0.), [30., 1.8]);
        }
    }
    // The way in, with red doors under the stairs' big window.
    s.block(WHITE, [1.5, 1., 15., 13.], 0., TOP);
    let front = Vec3::new(-2.6, 0., -5.5);
    s.square_pane(PANE, front + Vec3::Y * 4., Vec2::NEG_Y, [5.4, 9.]);
    for u in [-1.8, 0., 1.8] {
        let at = front + Vec3::new(u, LOW, -0.03);
        s.square_pane(RED, at, Vec2::NEG_Y, [1.5, 2.6]);
    }
}

/// The hall, the stage and the canteen in one low piece, which opens from end to end for parties.
fn hall(s: &mut Site) {
    white(s, [18., 3., 32., 16.], 0., 5.4);
    for side in [-1., 1.] {
        band(
            s,
            Vec3::new(20., 1.4, 3. + side * 8.),
            Vec2::new(0., side),
            [27., 2.8],
        );
    }
}

/// Five floors for the students: each had a room and a tiny balcony to be photographed on.
fn studios(s: &mut Site) {
    let plan = [39.5, 1.5, 11., 19.];
    white(s, plan, 0., 17.8);
    for f in 0..5 {
        let y = 1.4 + 3.3 * f as f32;
        for z in bays(16., 4) {
            let at = Vec3::new(45., y, 1.5 + z);
            s.square_pane(PANE, at, Vec2::X, [2.8, 2.2]);
            if f > 0 && s.near() {
                s.block(WHITE, [45.7, 1.5 + z, 1.4, 2.2], y - 0.5, y - 0.3);
                s.block(STEEL, [46.3, 1.5 + z, 0.1, 2.2], y + 0.4, y + 0.5);
            }
            let at = Vec3::new(34., y, 1.5 + z);
            if y > 5.4 {
                s.square_pane(PANE, at, Vec2::NEG_X, [1.6, 1.6]);
            }
        }
    }
}
