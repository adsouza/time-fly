//! The convent of St John at Müstair, in the last valley before Italy. `+x` runs east-north-east, to the
//! three apses with the painted walls of Charlemagne's time.
use super::*;

const WALL: Colour = [236, 230, 214];
const STONE: Colour = [186, 176, 156];
const SHINGLE: Colour = [122, 106, 90];

pub(super) fn convent(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let early = phase == "charlemagne";
    s.with_finish(Finish::Plaster, |s| {
        church(s, phase);
        if !early {
            planta(s);
        }
        yards(s, early);
    });
    if phase == "now" {
        chapel(s);
        graves(s);
    }
}

fn church(s: &mut Site, phase: &str) {
    let late = phase == "now";
    let plan = [-7., 0., 24., 21.];
    let top = if late { 11. } else { 10. };
    s.block(WALL, plan, 0., top);
    let rise = if late { 9.6 } else { 5. };
    s.taper(SHINGLE, [-7., 0., 25.6, 22.6], top, top + rise, [25.6, 0.3]);
    if s.near() {
        let gable = [
            Vec2::new(-10.4, 0.),
            Vec2::new(10.4, 0.),
            Vec2::new(0., rise),
        ];
        for (x, out) in [(-19.85, Vec2::NEG_X), (5.85, Vec2::X)] {
            s.relief(WALL, Vec3::new(x, top, 0.), out, &gable, 0.5);
        }
    }
    let n = s.steps(16, 12, 8);
    for (z, r, h) in [(-7., 2.7, 7.), (0., 3.4, 9.), (7., 2.7, 7.)] {
        let p = Vec2::new(5., z);
        s.post(WALL, p, &[(r, 0.), (r, h)], n);
        s.post(SHINGLE, p, &[(r + 0.5, h), (0.2, h + 2.)], n);
        // Flat blind arches run round the walls and the apses.
        for a in [-0.9_f32, 0., 0.9] {
            let v = Vec2::from_angle(a);
            let at = point(p + v * (r + 0.02), 1.6);
            s.light([214, 206, 186], at, v, [1.4, h - 2.6], false);
            if a == 0. {
                s.light(DARK, at + point(v * 0.06, 2.4), v, [0.7, 2.], false);
            }
        }
    }
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for x in bays(22., 5) {
            let at = Vec3::new(-7. + x, 1., side * 10.54);
            s.light([214, 206, 186], at, out, [3., 8.4], false);
            let window = at + Vec3::new(0., 3.4, side * 0.06);
            if late {
                s.light(PANE, window, out, [1.5, 4.4], true);
            } else {
                s.light(DARK, window + Vec3::Y, out, [0.9, 2.2], false);
            }
        }
    }
    let door = Vec3::new(-19.05, LOW, 0.);
    s.light(STONE, door, Vec2::NEG_X, [3., 4.4], late);
    s.light(OAK, door - Vec3::X * 0.06, Vec2::NEG_X, [2., 3.6], late);
    if late {
        // The bell tower on the south was finished about 1597, with a flat saddle roof.
        let p = Vec2::new(-1., 13.6);
        s.block(WALL, [p.x, p.y, 6.4, 6.4], 0., 22.);
        for y in [9., 15.4] {
            s.block(STONE, [p.x, p.y, 6.8, 6.8], y, y + 0.4);
        }
        s.louvres(p, 3.22, [2., 1.1, 17., 3.], false);
        s.ridged(SHINGLE, [p.x, p.y, 7.4, 7.4], 22., 2.8);
        cross(s, p, 24.6, 1.6);
    }
}

/// The Planta Tower of about 960, where nuns could shut themselves in. Its teeth are cut like swallows' tails.
fn planta(s: &mut Site) {
    let p = Vec2::new(-14., -17.6);
    s.block(STONE, [p.x, p.y, 13., 11.], 0., 17.4);
    let [x, z] = [6.2, 5.2];
    let c = [
        Vec2::new(-x, -z),
        Vec2::new(x, -z),
        Vec2::new(x, z),
        Vec2::new(-x, z),
    ];
    for i in 0..4 {
        s.merlons(
            STONE,
            [p + c[i], p + c[(i + 1) % 4]],
            17.4,
            2.8,
            [1.6, 1.4, 0.6],
        );
    }
    s.taper(SHINGLE, [p.x, p.y, 11.6, 9.6], 17.5, 20.6, [6., 0.3]);
    for (v, far, n) in [
        (Vec2::NEG_Y, 5.54, 3),
        (Vec2::Y, 5.54, 3),
        (Vec2::X, 6.54, 2),
        (Vec2::NEG_X, 6.54, 2),
    ] {
        for y in [5., 9., 13.] {
            for u in bays(10., n) {
                s.square_pane(DARK, point(p + v * far + v.perp() * u, y), v, [0.8, 1.2]);
            }
        }
    }
}

fn yards(s: &mut Site, early: bool) {
    let h = if early { 6. } else { 9. };
    let c = if early { STONE } else { WALL };
    let parts: [[f32; 4]; 5] = [
        [-36., -22., 32., 9.],
        [-36., 18., 40., 9.],
        [-55., -2., 9., 50.],
        [-24., -3., 8., 34.],
        [-37., 48., 42., 10.],
    ];
    for (i, plan) in parts.into_iter().enumerate() {
        if early && i == 4 {
            continue;
        }
        s.range([c, SHINGLE], plan, h, 4.);
    }
    s.block([140, 160, 98], [-39., -2., 22., 32.], 0., LOW);
    if early {
        return;
    }
    // The upper yard with its two gate towers, and the barns.
    s.range([OAK, SHINGLE], [-58., 38., 10., 30.], 8., 4.);
    for z in [-28., 28.] {
        let p = Vec2::new(-59., z);
        s.block(WALL, [p.x, p.y, 7., 7.], 0., 12.);
        s.merlons(
            WALL,
            [p + Vec2::new(-3.4, -3.2), p + Vec2::new(-3.4, 3.2)],
            12.,
            2.2,
            [1.2, 1.2, 0.6],
        );
        s.taper(SHINGLE, [p.x + 0.5, p.y, 6., 6.6], 12., 14.6, [0.3, 4.]);
        s.light(
            DARK,
            Vec3::new(p.x - 3.54, LOW, z),
            Vec2::NEG_X,
            [3., 4.2],
            false,
        );
    }
}

/// The Chapel of the Holy Cross, as old as the church: timber cut for its ceiling grew in 788.
fn chapel(s: &mut Site) {
    let p = Vec2::new(-5., 49.);
    s.with_finish(Finish::Plaster, |s| {
        s.block(WALL, [p.x, p.y, 5.6, 9.], 0., 8.);
        s.ridged(SHINGLE, [p.x, p.y, 6.4, 9.8], 8., 3.6);
        for (x, z) in [(2.8, 0.), (0., 4.4), (0., -4.4)] {
            let q = p + Vec2::new(x, z);
            s.post(WALL, q, &[(2.2, 0.), (2.2, 6.4)], 12);
            s.post(SHINGLE, q, &[(2.6, 6.4), (0.2, 8.)], 12);
        }
    });
}

fn graves(s: &mut Site) {
    s.block([128, 154, 90], [17., 4., 14., 38.], 0., LOW);
    if !s.near() {
        return;
    }
    for i in 0..24 {
        let p = Vec2::new(12.6 + 4.2 * (i % 3) as f32, -12. + 4.4 * (i / 3) as f32);
        cross(s, p, LOW, 1.3);
    }
}
