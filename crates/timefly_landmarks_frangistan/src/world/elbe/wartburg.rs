//! The Wartburg over Eisenach, on its long narrow rock: the landgraves' hall of about 1160, and the room
//! where Luther hid in 1521 and put the New Testament into German. `+x` is east; the gate is north, `-z`.
use super::*;

const STONE: Colour = [196, 172, 134];
const TIMBER: Colour = [104, 78, 58];
const LEAD: Colour = [108, 112, 118];
const ROCK: Colour = [132, 116, 96];

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase;
    let new = phase == Some("now");
    rim(s);
    s.with_finish(Finish::Stone, |s| {
        hall(s, new);
        keep(s, new);
        if phase != Some("landgrave") {
            south_tower(s);
        }
    });
    outer_ward(s);
    if new {
        middle(s);
    }
}

fn rim(s: &mut Site) {
    const RIM: [Vec2; 12] = [
        Vec2::new(21., 8.),
        Vec2::new(23., 26.),
        Vec2::new(19., 66.),
        Vec2::new(-4., 82.),
        Vec2::new(-20., 82.),
        Vec2::new(-27., 52.),
        Vec2::new(-27., 24.),
        Vec2::new(-22., 2.),
        Vec2::new(-14., -36.),
        Vec2::new(-5., -70.),
        Vec2::new(8., -76.),
        Vec2::new(22., -62.),
    ];
    s.polygon([150, 144, 126], &RIM, 0., LOW);
    for i in 0..RIM.len() {
        let [a, b] = [RIM[i], RIM[(i + 1) % RIM.len()]];
        s.strip(ROCK, [a, b], [-9., 1.], 2.2);
        s.strip(
            STONE,
            [a, b],
            [0., if i == 8 || i == 7 { 5. } else { 2.4 }],
            1.1,
        );
        if s.near() {
            s.boulder(ROCK, a, -7., 4.4);
            s.boulder(ROCK, 0.5 * (a + b), -7., 3.8);
        }
    }
}

/// The great hall: three floors of round arches, one row over another.
fn hall(s: &mut Site, new: bool) {
    let plan = [12.6, 40., 14., 38.];
    let [x, z, l, w] = plan;
    let top = if new { 17. } else { 15. };
    s.block(STONE, plan, 0., top);
    s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
        let roof = if new { LEAD } else { TILES };
        s.ridged(
            roof,
            [0., 0., w + 0.8, l + 1.2],
            top,
            if new { 8. } else { 6. },
        );
    });
    for (side, face) in [(-1., x - 0.5 * l), (1., x + 0.5 * l)] {
        let out = Vec2::new(side, 0.);
        for (y, n, per) in [(1.4, 4, 3), (6.2, 5, 3), (11.2, 5, 5)] {
            for u in bays(w - 2., n) {
                let bay = (w - 2.) / n as f32;
                let at = Vec3::new(face, y, z + u);
                s.light(
                    [222, 204, 168],
                    at - Vec3::Y * 0.2,
                    out,
                    [bay - 1.2, 3.9],
                    false,
                );
                if !s.near() {
                    s.light(
                        DARK,
                        at + Vec3::X * side * 0.04,
                        out,
                        [bay - 2., 3.1],
                        false,
                    );
                    continue;
                }
                for v in bays(bay - 1.8, per) {
                    let wide = (bay - 1.8) / per as f32 - 0.3;
                    let at = at + Vec3::new(side * 0.05, 0.2, v);
                    s.light(DARK, at, out, [wide, 2.6], false);
                }
            }
        }
        for y in [5.4, 10.4] {
            s.block([222, 204, 168], [face, z, 0.5, w], y, y + 0.3);
        }
    }
    if new {
        // The restorers' lion and dragon look out from the ends of the roof.
        for end in [-1., 1.] {
            let p = Vec2::new(x, z + end * 0.5 * w);
            s.steep(STONE, p, [0.8, top + 7., top + 10.], 5);
        }
    }
}

fn keep(s: &mut Site, new: bool) {
    let p = Vec2::new(5.6, 12.4);
    if new {
        let w = 8.4;
        s.block(STONE, [p.x, p.y, w, w], 0., 27.);
        s.block(STONE, [p.x, p.y, w + 1.4, w + 1.4], 25.4, 27.6);
        for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for u in bays(w + 1.4, s.steps(5, 5, 3)) {
                let q = p + v * (0.5 * w + 0.4) + v.perp() * u;
                s.block(STONE, [q.x, q.y, 1., 1.], 27.6, 28.8);
            }
        }
        s.taper(LEAD, [p.x, p.y, w - 1., w - 1.], 27.6, 33., [1.6, 1.6]);
        s.louvres(p, 4.2, [2., 1.1, 20., 3.2], false);
        cross(s, p, 33., 3.);
    } else {
        tower(s, [STONE, TILES], p, 4.6, [22., 27.]);
        s.louvres(p, 4.6, [1., 0.8, 16., 2.], false);
    }
}

fn south_tower(s: &mut Site) {
    let p = Vec2::new(-13., 74.);
    let half = 3.8;
    s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 0., 21.);
    s.block(
        [176, 154, 120],
        [p.x, p.y, 2. * half - 1.4, 2. * half - 1.4],
        20.8,
        21.06,
    );
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        for u in bays(2. * half, 4) {
            let q = p + v * (half - 0.4) + v.perp() * u;
            s.block(STONE, [q.x, q.y, 0.9, 0.9], 21., 22.4);
        }
        for y in [7., 14.] {
            s.light(DARK, point(p + v * half, y), v, [0.5, 1.6], false);
        }
    }
}

/// A house of timber frames over a stone floor: `[x, z, l, w]`, with its ridge along `x`.
fn framed(s: &mut Site, [x, z, l, w]: [f32; 4], [stone, eaves, rise]: [f32; 3]) {
    s.block(STONE, [x, z, l, w], 0., stone);
    s.block(PLASTER, [x, z, l + 0.5, w + 0.5], stone, eaves);
    s.ridged(TILES, [x, z, l + 1.4, w + 1.6], eaves, rise);
    if !s.near() {
        return;
    }
    let (hl, hw) = (0.5 * l + 0.27, 0.5 * w + 0.27);
    let n = (l / 2.2) as usize;
    for side in [-1., 1.] {
        for i in 0..=n {
            let u = l * (i as f32 / n as f32 - 0.5);
            let foot = Vec3::new(x + u, stone, z + side * hw);
            s.beam(TIMBER, foot, foot + Vec3::Y * (eaves - stone), 0.12);
            if i % 3 == 0 && i < n {
                let to = foot + Vec3::new(l / n as f32, eaves - stone, 0.);
                s.beam(TIMBER, foot, to, 0.1);
            } else if i < n {
                let at = foot + Vec3::new(0.5 * l / n as f32, 0.8, 0.);
                s.square_pane(PANE, at, Vec2::new(0., side), [0.9, 1.2]);
            }
        }
        for y in [stone, 0.5 * (stone + eaves), eaves] {
            let a = Vec3::new(x - hl, y, z + side * hw);
            s.beam(TIMBER, a, a + Vec3::X * 2. * hl, 0.12);
            let b = Vec3::new(x + side * hl, y, z - hw);
            s.beam(TIMBER, b, b + Vec3::Z * 2. * hw, 0.12);
        }
        for i in 0..=3 {
            let foot = Vec3::new(x + side * hl, stone, z + 2. * hw * (i as f32 / 3. - 0.5));
            s.beam(TIMBER, foot, foot + Vec3::Y * (eaves - stone), 0.12);
        }
    }
}

/// The first yard: the gate, the knights' house and the bailiff's, with Luther's room, and roofed walks
/// along both walls.
fn outer_ward(s: &mut Site) {
    s.placed(Vec2::new(5., -57.), 0.42, |s| {
        framed(s, [0., 0., 16., 9.], [4., 8., 5.5]);
    });
    s.placed(Vec2::new(-2.6, -42.), 0.5 * PI + 0.27, |s| {
        framed(s, [0., 0., 17., 7.6], [3.6, 7.6, 5.]);
        if s.near() {
            // Luther's window looks west over the forest.
            s.square_pane(
                [232, 190, 96],
                Vec3::new(2.4, 4.6, 4.2),
                Vec2::Y,
                [1.2, 1.4],
            );
        }
    });
    let gate = Vec2::new(15.4, -58.);
    s.block(STONE, [gate.x, gate.y, 6., 8.], 0., 9.);
    s.ridged(TILES, [gate.x, gate.y, 7., 9.], 9., 5.);
    s.light(
        DARK,
        Vec3::new(gate.x, LOW, gate.y - 4.),
        Vec2::NEG_Y,
        [3., 4.6],
        false,
    );
    for line in [
        [
            Vec2::new(12., -50.),
            Vec2::new(9.6, -34.),
            Vec2::new(8.6, -22.),
            Vec2::new(14., -3.),
        ],
        [
            Vec2::new(-8.4, -32.),
            Vec2::new(-10., -26.),
            Vec2::new(-11., -20.),
            Vec2::new(-12.6, -13.),
        ],
    ] {
        for [a, b] in [[line[0], line[1]], [line[1], line[2]], [line[2], line[3]]] {
            s.strip(STONE, [a, b], [0., 3.], 1.2);
            s.strip(PLASTER, [a, b], [3., 5.4], 2.4);
            s.strip(TILES, [a, b], [5.4, 6.2], 3.2);
            s.strip(TILES, [a, b], [6.2, 7.], 1.4);
        }
    }
    // The oldest cistern, and the store at the back wall.
    s.post(
        STONE,
        Vec2::new(-4., 47.),
        &[(3.6, 0.), (3.6, 1.2)],
        s.steps(16, 12, 8),
    );
    s.post(
        WATER,
        Vec2::new(-4., 47.),
        &[(3., 0.), (3., 1.24)],
        s.steps(16, 12, 8),
    );
    s.placed(Vec2::new(-17., 42.), 0.5 * PI, |s| {
        framed(s, [0., 0., 13., 12.], [3.4, 6., 5.]);
    });
}

/// What Ritgen built between the yards from 1853: a gate hall, the new women's house and a hall for the
/// weapons.
fn middle(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (at, [l, w], [top, rise]) in [
            (Vec2::new(-1.6, 1.4), [6., 10.4], [9., 4.]),
            (Vec2::new(-11., -3.), [13., 17.], [10., 6.]),
            (Vec2::new(13., 6.), [11., 15.], [15., 6.]),
        ] {
            s.block(STONE, [at.x, at.y, l, w], 0., top);
            s.placed(at, 0.5 * PI, |s| {
                s.ridged(LEAD, [0., 0., w + 0.6, l + 0.8], top, rise)
            });
            for side in [-1., 1.] {
                for z in bays(w, 3) {
                    for y in [2., 6.4, 10.8] {
                        if y + 3. < top {
                            let p = Vec3::new(at.x + side * 0.5 * l, y, at.y + z);
                            s.light(PANE, p, Vec2::new(side, 0.), [1.3, 2.6], false);
                        }
                    }
                }
            }
        }
        for side in [-1., 1.] {
            let p = Vec3::new(-1.6, LOW, 1.4 + side * 5.2);
            s.light(DARK, p, Vec2::new(0., side), [3.4, 4.8], false);
        }
    });
}
