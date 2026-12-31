//! The Fagus works at Alfeld, which made wooden lasts for shoes. In 1911 a young architect hung its walls
//! on the outside like curtains of glass, and left the posts out of its corners. `+z` is its long front.
use super::*;

const YELLOW: Colour = [212, 180, 118];
const SOOT: Colour = [58, 56, 56];
const GLASS: Colour = [120, 146, 158];
const STEEL: Colour = [54, 60, 64];
const FLOOR: f32 = 3.8;
const TOP: f32 = 12.;
/// The front wall and how deep the main building is.
const FRONT: f32 = 27.;
const DEEP: f32 = 13.;

pub(super) fn works(s: &mut Site) {
    let phase = s.phase;
    let small = phase == Some("first");
    s.with_finish(Finish::Matte, |s| {
        main_building(s, if small { 12. } else { -16. });
        entrance(s);
        halls(s, small);
        store(s);
        chimney(s, phase == Some("now"));
        if !small {
            power_house(s);
        }
    });
    s.block(COBBLES, [0., FRONT + 2.4, 120., 4.4], 0., LOW);
    for i in 0..5 {
        tree(
            s,
            Vec2::new(-54. + 9. * i as f32, 27.),
            6. + (i % 3) as f32,
            i,
        );
    }
}

/// Three floors of offices behind glass from the ground to the roof, between brick posts that lean back.
fn main_building(s: &mut Site, west: f32) {
    let east = 53.;
    let (x, l) = (0.5 * (west + east), east - west);
    let z = FRONT - 0.5 * DEEP;
    s.block(SOOT, [x, z, l + 0.1, DEEP + 0.1], 0., LOW + 0.3);
    s.block(GLASS, [x, z, l, DEEP], LOW + 0.3, TOP);
    s.block(YELLOW, [x, z, l + 0.3, DEEP + 0.3], TOP, TOP + 1.1);
    s.block(SOOT, [x, z, l - 0.6, DEEP - 0.6], TOP + 1.1, TOP + 1.2);
    let n = (l / 5.3).round() as usize;
    let bay = l / n as f32;
    for (side, edge) in [(1., FRONT), (-1., FRONT - DEEP)] {
        for i in 1..n {
            let u = west + bay * i as f32;
            // The posts lean back by a hand's breadth, so the glass seems to float before them.
            s.loft(
                YELLOW,
                Vec3::new(u, LOW + 0.3, edge + side * 0.02),
                Vec3::new(u, TOP, edge - side * 0.18),
                Vec2::new(0.8, 0.5),
            );
        }
        for i in 0..n {
            let u = west + bay * (i as f32 + 0.5);
            curtain(
                s,
                Vec3::new(u, 0., edge + side * 0.05),
                Vec2::new(0., side),
                bay - 0.9,
            );
        }
    }
    for (side, edge) in [(-1., west), (1., east)] {
        for u in bays(DEEP, 2) {
            let at = Vec3::new(edge + side * 0.05, 0., z + u);
            curtain(s, at, Vec2::new(side, 0.), 0.5 * DEEP - 0.2);
        }
        let u = edge - side * 0.1;
        s.block(YELLOW, [u, z, 0.4, 0.7], LOW + 0.3, TOP);
    }
}

/// One bay of the glass wall: thin steel bars, and grey plates where the floors are.
fn curtain(s: &mut Site, at: Vec3, out: Vec2, w: f32) {
    for f in 0..3 {
        let y = LOW + 0.3 + FLOOR * f as f32;
        if f > 0 {
            s.square_pane(SOOT, at + Vec3::Y * (y - 0.3), out, [w, 0.8]);
        }
        if !s.near() {
            continue;
        }
        let up = at + point(out * 0.03, 0.);
        for k in 1..s.steps(4, 2, 1) {
            let v = y + 0.5 + (FLOOR - 0.8) * k as f32 / s.steps(4, 2, 1) as f32;
            s.square_pane(STEEL, up + Vec3::Y * v, out, [w, 0.07]);
        }
    }
    if s.near() {
        let up = at + point(out * 0.03, 0.);
        let n = s.steps(4, 2, 1);
        for k in 0..=n {
            let u = w * (k as f32 / n as f32 - 0.5);
            let c = up + point(out.perp() * u, LOW + 0.3);
            s.square_pane(STEEL, c, out, [0.08, TOP - LOW - 0.3]);
        }
    }
}

/// The way in: a block of yellow brick with grooves in it, and a clock over the door.
fn entrance(s: &mut Site) {
    let x = 57.;
    let z = FRONT - 5.;
    s.block(YELLOW, [x, z, 8., 18.], 0., TOP + 2.2);
    s.block(SOOT, [x, z, 8.2, 18.2], 0., LOW + 0.3);
    let front = z + 9.;
    for i in 0..s.steps(16, 8, 0) {
        let y = 1.6 + (TOP - 0.4) * i as f32 / s.steps(16, 8, 1) as f32;
        s.square_pane([178, 146, 92], Vec3::new(x, y, front), Vec2::Y, [8., 0.12]);
    }
    s.square_pane(SOOT, Vec3::new(x, LOW, front + 0.04), Vec2::Y, [3.4, 3.8]);
    s.square_pane(OAK, Vec3::new(x, LOW, front + 0.1), Vec2::Y, [2., 3.]);
    s.block(YELLOW, [x, front + 0.9, 4.6, 1.8], 4.3, 4.8);
    let clock = Vec3::new(x, TOP - 0.2, front + 0.05);
    s.medal(PLASTER, clock, Vec2::Y, 1.);
    if s.near() {
        s.rod(
            DARK,
            clock + Vec3::Z * 0.06,
            clock + Vec3::new(0., 0.7, 0.06),
            0.05,
        );
        s.rod(
            DARK,
            clock + Vec3::Z * 0.06,
            clock + Vec3::new(0.5, 0.1, 0.06),
            0.05,
        );
    }
    for y in [5.4, 8.8] {
        s.square_pane(PANE, Vec3::new(x, y, front + 0.04), Vec2::Y, [2.6, 1.7]);
    }
}

/// The long low workshop behind, lit from its roof.
fn halls(s: &mut Site, small: bool) {
    let west = if small { -20. } else { -60. };
    let (x, l) = (0.5 * (west + 60.), 60. - west);
    let [a, b] = [-14., FRONT - DEEP];
    let (z, w) = (0.5 * (a + b), b - a);
    s.block(YELLOW, [x, z, l, w], 0., 6.4);
    s.block(SOOT, [x, z, l + 0.1, w + 0.1], 0., LOW + 0.3);
    s.block(LEAD, [x, z, l - 0.6, w - 0.6], 6.4, 6.6);
    let n = (l / 10.) as usize;
    for u in bays(l, n) {
        // Glass roofs like tents.
        s.taper(GLASS, [x + u, z, 5., w - 4.], 6.6, 8.6, [0.2, w - 4.]);
        for (side, edge) in [(-1., a), (1., b)] {
            if side > 0. && u + x > if small { 12. } else { -16. } {
                continue;
            }
            let at = Vec3::new(x + u, 2., edge);
            s.square_pane(GLASS, at, Vec2::new(0., side), [6.4, 3.4]);
        }
    }
}

/// Four floors for the lasts to dry in, almost without windows.
fn store(s: &mut Site) {
    let rect = [13., -22., 16., 16.];
    s.block(YELLOW, rect, 0., 16.6);
    s.block(SOOT, [13., -22., 16.1, 16.1], 0., LOW + 0.3);
    s.block(YELLOW, [13., -22., 16.6, 16.6], 16.6, 17.6);
    for y in [2.4, 6.4, 10.4, 14.] {
        for u in bays(16., 6) {
            for side in [-1., 1.] {
                let at = Vec3::new(13. + u, y, -22. + side * 8.);
                s.square_pane(PANE, at, Vec2::new(0., side), [0.7, 1.3]);
                let at = Vec3::new(13. + side * 8., y, -22. + u);
                s.square_pane(PANE, at, Vec2::new(side, 0.), [0.7, 1.3]);
            }
        }
    }
}

fn power_house(s: &mut Site) {
    s.block(YELLOW, [-8., -21., 18., 14.], 0., 9.);
    s.block(SOOT, [-8., -21., 18.1, 14.1], 0., LOW + 0.3);
    s.block(YELLOW, [-8., -21., 18.4, 14.4], 9., 9.8);
    for u in bays(18., 4) {
        let at = Vec3::new(-8. + u, 1.8, -28.);
        s.square_pane(GLASS, at, Vec2::NEG_Y, [3., 5.8]);
    }
}

fn chimney(s: &mut Site, ringed: bool) {
    let p = Vec2::new(-22., -19.);
    let n = s.steps(16, 10, 6);
    s.block(YELLOW, [p.x, p.y, 5., 5.], 0., 5.);
    s.post(YELLOW, p, &[(1.9, 5.), (1.2, 36.), (1.4, 37.)], n);
    if ringed && s.near() {
        for y in [12., 19., 26., 33.] {
            let r = 1.96 - 0.7 * (y - 5.) / 31.;
            s.post(SOOT, p, &[(r, y), (r, y + 0.3)], n);
        }
    }
}
