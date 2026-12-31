//! The beasts of the Totally Kid Carousel: foam and fibreglass made exactly as local children drew
//! them, so no two are alike and hardly any is like the animal it is named for. Their legs don't
//! match, their eyes are as large as saucers, and their colours come from a box of felt pens.
//!
//! Each looks along `+x` with its feet at `y` 0, and its pole goes through its middle.
use super::*;

const INK: Colour = [30, 28, 34];
const WHITE: Colour = [246, 244, 238];
const RED: Colour = [222, 48, 44];
const ORANGE: Colour = [242, 130, 40];
const YELLOW: Colour = [250, 212, 50];
const GREEN: Colour = [70, 170, 74];
const LIME: Colour = [162, 212, 66];
const TEAL: Colour = [40, 172, 172];
const SKY: Colour = [92, 180, 236];
const BLUE: Colour = [46, 88, 200];
const PURPLE: Colour = [134, 72, 178];
const PINK: Colour = [244, 124, 172];
const BROWN: Colour = [144, 92, 54];
const GREY: Colour = [150, 154, 166];
const TAN: Colour = [218, 176, 116];
/// The pens in the order of a rainbow.
const PENS: [Colour; 7] = [RED, ORANGE, YELLOW, GREEN, SKY, BLUE, PURPLE];

/// Something a child gave a beast besides its body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bit {
    /// Ears this tall.
    Ears(f32),
    /// Ears that hang or flap at the sides, this wide.
    Flaps(f32),
    Trunk,
    Mane,
    Humps(usize),
    Horns,
    Antlers,
    Spots,
    Stripes,
    Teeth,
    /// A tail this long.
    Tail(f32),
    Beak,
    Wings,
    /// Little spiders that sit all over it.
    Spiders,
    Shell,
    Spikes,
    Saddle,
    Hat,
}

/// What shape it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Shape {
    /// A body with this many legs: its length and height, its legs' length and its neck's, and
    /// its head's size.
    Beast(usize, [f32; 5]),
    Spider,
    Octopus,
    Snake,
    Fish,
    Caterpillar,
}

/// One figure: its shape, its colours (body, head and legs, trimmings) and its bits.
pub(super) struct Critter(pub Shape, pub [Colour; 3], pub &'static [Bit]);

use Bit::*;
use Shape::*;

/// All thirty-six, in the order they go round: three abreast in twelve rows.
pub(super) const ALL: [Critter; 36] = [
    // The yellow horse with spiders on it.
    Critter(
        Beast(4, [1.2, 0.44, 0.62, 0.42, 0.2]),
        [YELLOW, YELLOW, BROWN],
        &[Mane, Ears(0.16), Tail(0.5), Spiders],
    ),
    Critter(Spider, [INK, RED, YELLOW], &[Spikes]),
    Critter(
        Beast(4, [1.1, 0.62, 0.5, 0.05, 0.3]),
        [GREY, GREY, PINK],
        &[Flaps(0.4), Trunk, Tail(0.3), Saddle],
    ),
    // The deer with its teeth showing.
    Critter(
        Beast(4, [1.05, 0.38, 0.7, 0.4, 0.2]),
        [BROWN, TAN, WHITE],
        &[Antlers, Teeth, Spots, Tail(0.12)],
    ),
    Critter(Octopus, [PURPLE, PINK, YELLOW], &[]),
    Critter(
        Beast(4, [0.72, 0.3, 0.42, 0.18, 0.22]),
        [TAN, TAN, INK],
        &[Ears(0.32), Tail(0.3), Hat],
    ),
    Critter(
        Beast(4, [1.0, 0.42, 0.72, 1.0, 0.18]),
        [YELLOW, ORANGE, BROWN],
        &[Spots, Horns, Tail(0.4)],
    ),
    Critter(
        Beast(4, [1.1, 0.46, 0.46, 0.12, 0.28]),
        [ORANGE, YELLOW, RED],
        &[Mane, Teeth, Tail(0.6)],
    ),
    Critter(Fish, [SKY, BLUE, ORANGE], &[Stripes]),
    Critter(
        Beast(4, [1.15, 0.46, 0.72, 0.5, 0.2]),
        [TAN, BROWN, RED],
        &[Humps(2), Saddle, Tail(0.4)],
    ),
    Critter(
        Beast(4, [0.95, 0.4, 0.45, 0.1, 0.26]),
        [INK, INK, LIME],
        &[Ears(0.24), Tail(0.7)],
    ),
    Critter(
        Beast(4, [1.2, 0.5, 0.66, 0.2, 0.26]),
        [WHITE, WHITE, INK],
        &[Spots, Horns, Tail(0.55), Saddle],
    ),
    Critter(Snake, [GREEN, LIME, RED], &[Stripes]),
    Critter(
        Beast(4, [1.15, 0.54, 0.7, 0.18, 0.28]),
        [BROWN, BROWN, YELLOW],
        &[Antlers, Tail(0.12)],
    ),
    Critter(
        Beast(2, [0.8, 0.6, 0.5, 0.3, 0.22]),
        [PINK, PINK, ORANGE],
        &[Beak, Wings, Tail(0.3)],
    ),
    Critter(
        Beast(4, [1.3, 0.24, 0.28, 0.08, 0.2]),
        [LIME, GREEN, YELLOW],
        &[Spikes, Teeth, Tail(0.9)],
    ),
    Critter(Caterpillar, [GREEN, YELLOW, PURPLE], &[]),
    Critter(
        Beast(4, [1.1, 0.42, 0.68, 0.4, 0.2]),
        [WHITE, WHITE, INK],
        &[Stripes, Mane, Ears(0.18), Tail(0.4)],
    ),
    // The rider in a slicker lent the beast the coat.
    Critter(
        Beast(5, [0.9, 0.7, 0.4, 0.1, 0.3]),
        [YELLOW, SKY, RED],
        &[Hat, Teeth],
    ),
    Critter(
        Beast(4, [0.95, 0.56, 0.24, 0.16, 0.2]),
        [GREEN, LIME, BROWN],
        &[Shell, Tail(0.16)],
    ),
    Critter(
        Beast(4, [0.8, 0.46, 0.4, 0.06, 0.28]),
        [WHITE, PINK, SKY],
        &[Ears(0.55), Tail(0.12)],
    ),
    Critter(
        Beast(4, [1.3, 0.6, 0.6, 0.7, 0.24]),
        [TEAL, TEAL, ORANGE],
        &[Spikes, Teeth, Tail(0.9)],
    ),
    Critter(Spider, [PURPLE, SKY, LIME], &[]),
    Critter(
        Beast(4, [1.05, 0.52, 0.36, 0.06, 0.28]),
        [PINK, PINK, RED],
        &[Flaps(0.18), Tail(0.2), Spots],
    ),
    Critter(
        Beast(4, [1.15, 0.42, 0.68, 0.46, 0.2]),
        [WHITE, WHITE, PURPLE],
        &[Horns, Mane, Wings, Tail(0.6)],
    ),
    Critter(Fish, [ORANGE, RED, YELLOW], &[Teeth]),
    Critter(
        Beast(4, [1.1, 0.46, 0.5, 0.12, 0.28]),
        [ORANGE, ORANGE, INK],
        &[Stripes, Ears(0.14), Teeth, Tail(0.65)],
    ),
    Critter(
        Beast(2, [0.7, 0.9, 0.3, 0.04, 0.26]),
        [INK, INK, ORANGE],
        &[Beak, Wings],
    ),
    Critter(
        Beast(3, [1.0, 0.44, 0.54, 0.3, 0.26]),
        [RED, BLUE, YELLOW],
        &[Ears(0.2), Spots, Tail(0.5)],
    ),
    Critter(Octopus, [ORANGE, RED, SKY], &[Hat]),
    Critter(
        Beast(4, [0.85, 0.36, 0.44, 0.14, 0.24]),
        [BROWN, TAN, RED],
        &[Flaps(0.22), Tail(0.4), Saddle],
    ),
    Critter(
        Beast(4, [1.25, 0.66, 0.34, 0.04, 0.34]),
        [PURPLE, PURPLE, PINK],
        &[Teeth, Ears(0.1), Tail(0.14)],
    ),
    Critter(
        Beast(6, [1.3, 0.36, 0.4, 0.3, 0.24]),
        [SKY, YELLOW, PINK],
        &[Stripes, Horns, Tail(0.5)],
    ),
    Critter(Snake, [RED, ORANGE, INK], &[Spots]),
    Critter(
        Beast(2, [0.8, 0.5, 0.7, 0.6, 0.18]),
        [SKY, SKY, YELLOW],
        &[Beak, Wings, Tail(0.4)],
    ),
    Critter(
        Beast(4, [1.1, 0.6, 0.5, 0.04, 0.32]),
        [GREY, GREY, WHITE],
        &[Horns, Tail(0.2), Saddle],
    ),
];

/// A ball `half` large about `at`.
fn ball(s: &mut Site, c: Colour, at: Vec3, half: Vec3) {
    // Hoofs, noses and pupils need few sides.
    let small = usize::from(half.max_element() < 0.13);
    let (n, rows) = [(8, 4), (5, 3), (4, 2)][(s.steps(0, 1, 2) + small).min(2)];
    let p = |i: usize, k: usize| {
        let (sin, cos) = (PI * i as f32 / rows as f32).sin_cos();
        let round = radial(k, n) * sin;
        at + half * Vec3::new(round.x, cos, round.y)
    };
    let part = s.m.round_part(c);
    for i in 0..rows {
        for k in 0..n {
            let quad = [p(i, k), p(i, k + 1), p(i + 1, k + 1), p(i + 1, k)];
            let ring: &[Vec3] = match i {
                0 => &[quad[0], quad[2], quad[3]],
                _ if i + 1 == rows => &[quad[0], quad[1], quad[2]],
                _ => &quad,
            };
            let out = 0.25 * quad.iter().sum::<Vec3>() - at;
            face(part, ring, out / (half * half));
        }
    }
}

/// Draws the figure with its feet at `foot`.
pub(super) fn draw(s: &mut Site, foot: f32, i: usize) {
    let Critter(shape, tones, bits) = &ALL[i];
    let up = foot * Vec3::Y;
    match *shape {
        Beast(legs, size) => beast(s, up, legs, size, *tones, bits),
        Spider => spider(s, up, *tones, bits),
        Octopus => octopus(s, up, *tones, bits),
        Snake => snake(s, up, *tones, bits),
        Fish => fish(s, up, *tones, bits),
        Caterpillar => caterpillar(s, up, *tones),
    }
    s.m.collide(up + 0.75 * Vec3::Y, Vec3::new(1.3, 1.2, 1.3));
}

/// Two round eyes that don't match, on a head `r` large at `at`.
fn eyes(s: &mut Site, at: Vec3, r: f32) {
    if !s.near() {
        return;
    }
    for (side, size) in [(-1., 0.36), (1., 0.28)] {
        let eye = at + r * Vec3::new(0.5, 0.42, 0.72 * side);
        ball(s, WHITE, eye, Vec3::splat(size * r));
        if s.full() {
            let look = eye + r * Vec3::new(0.2, 0.02, 0.16 * side);
            ball(s, INK, look, Vec3::splat(0.5 * size * r));
        }
    }
}

fn beast(
    s: &mut Site,
    up: Vec3,
    legs: usize,
    [long, high, leg, neck, head]: [f32; 5],
    tones: [Colour; 3],
    bits: &[Bit],
) {
    let [coat, face_tone, trim] = tones;
    let middle = up + (leg + 0.5 * high) * Vec3::Y;
    let half = Vec3::new(0.5 * long, 0.5 * high, 0.36 * high.max(0.34));
    ball(s, coat, middle, half);
    // Legs of one length on one side and another on the other, as drawn.
    for k in 0..legs {
        let row = k / 2;
        let rows = legs.div_ceil(2);
        let along = if rows == 1 {
            0.
        } else {
            row as f32 / (rows - 1) as f32 - 0.5
        };
        let side = if k % 2 == 0 { -0.6 } else { 0.6 };
        let top = middle + Vec3::new(0.76 * long * along, -0.1 * high, side * half.z);
        let bend = 0.1 * (chance(3 * k + legs) - 0.5);
        let sole = Vec3::new(top.x + bend, up.y + 0.05, top.z * 1.2);
        s.rod(face_tone, top, sole, 0.065);
        if s.full() {
            ball(s, trim, sole + 0.03 * Vec3::X, Vec3::new(0.11, 0.06, 0.08));
        }
    }
    let root = middle + Vec3::new(0.4 * long, 0.22 * high, 0.);
    let skull = root + Vec3::new(0.12 + 0.35 * neck, neck + 0.6 * head, 0.);
    s.rod(face_tone, root - 0.1 * Vec3::Y, skull, 0.1);
    ball(s, face_tone, skull, head * Vec3::new(1.15, 0.95, 0.85));
    eyes(s, skull, head);
    if s.near() && !bits.contains(&Trunk) && !bits.contains(&Beak) {
        let nose = skull + head * Vec3::new(1.1, -0.15, 0.);
        ball(s, trim, nose, Vec3::splat(0.22 * head));
    }
    let frame = Frame {
        middle,
        half,
        skull,
        head,
        tones,
    };
    for bit in bits {
        frame.add(s, *bit);
    }
}

/// Where a beast's body and head are, for what goes on them.
struct Frame {
    middle: Vec3,
    half: Vec3,
    skull: Vec3,
    head: f32,
    tones: [Colour; 3],
}

impl Frame {
    /// A point on its back or its side: `u` along it from -1 to 1, `v` round it from one side to
    /// the other.
    fn skin(&self, u: f32, v: f32) -> Vec3 {
        let (sin, cos) = v.sin_cos();
        let round = (1. - u * u).max(0.).sqrt();
        self.middle + self.half * Vec3::new(u, round * cos, round * sin)
    }

    fn add(&self, s: &mut Site, bit: Bit) {
        match bit {
            Ears(_) | Flaps(_) | Horns | Antlers | Hat | Teeth | Trunk | Beak => {
                self.on_head(s, bit);
            }
            _ => self.on_body(s, bit),
        }
    }

    fn on_head(&self, s: &mut Site, bit: Bit) {
        let [coat, face_tone, trim] = self.tones;
        let (at, r) = (self.skull, self.head);
        let pair = [-1., 1.];
        match bit {
            Ears(tall) => {
                for side in pair {
                    let mid = at + Vec3::new(-0.2 * r, 0.7 * r + 0.5 * tall, 0.5 * r * side);
                    ball(s, face_tone, mid, Vec3::new(0.05, 0.55 * tall, 0.3 * r));
                }
            }
            Flaps(wide) => {
                for side in pair {
                    let mid = at + Vec3::new(-0.3 * r, 0., side * (0.7 * r + 0.4 * wide));
                    ball(s, trim, mid, Vec3::new(0.05, 0.62 * wide, 0.5 * wide));
                }
            }
            Horns => {
                for side in pair {
                    let foot = at + Vec3::new(0., 0.8 * r, 0.4 * r * side);
                    s.rod(trim, foot, foot + Vec3::new(0.06, 0.24, 0.05 * side), 0.03);
                }
            }
            Antlers => {
                for side in pair {
                    let foot = at + Vec3::new(-0.1 * r, 0.8 * r, 0.4 * r * side);
                    let tip = foot + Vec3::new(-0.06, 0.42, 0.26 * side);
                    s.rod(trim, foot, tip, 0.03);
                    for t in [0.4, 0.7, 1.] {
                        let fork = foot.lerp(tip, t);
                        s.rod(trim, fork, fork + Vec3::new(0.14, 0.12, 0.02 * side), 0.022);
                    }
                }
            }
            Hat => {
                let brim = at + 0.8 * r * Vec3::Y;
                ball(s, RED, brim, Vec3::new(1.1 * r, 0.03, 1.1 * r));
                ball(
                    s,
                    RED,
                    brim + 0.1 * Vec3::Y,
                    Vec3::new(0.6 * r, 0.16, 0.6 * r),
                );
            }
            Teeth => {
                if s.near() {
                    let mouth = at + r * Vec3::new(0.98, -0.45, 0.);
                    s.block_at(INK, mouth, Vec3::new(0.12, 0.1, 1.1 * r));
                    for k in 0..5 {
                        let z = 0.22 * r * (k as f32 - 2.);
                        let tooth = mouth + Vec3::new(0.07, 0.01, z);
                        s.block_at(WHITE, tooth, Vec3::new(0.04, 0.09, 0.14 * r));
                    }
                }
            }
            Trunk => {
                let mut from = at + 0.9 * r * Vec3::X;
                for step in [[0.2, -0.16], [0.08, -0.26], [0.16, -0.12]] {
                    let to = from + Vec3::new(step[0], step[1], 0.);
                    s.rod(coat, from, to, 0.07);
                    from = to;
                }
            }
            Beak => {
                let tip = at + Vec3::new(1.9 * r, -0.1 * r, 0.);
                s.rod(trim, at + 0.7 * r * Vec3::X, tip, 0.35 * r);
            }
            _ => {}
        }
    }

    fn on_body(&self, s: &mut Site, bit: Bit) {
        let [coat, _, trim] = self.tones;
        match bit {
            Mane => {
                let root = self.skin(0.6, 0.);
                for k in 0..7 {
                    let at = root.lerp(self.skull + 0.7 * self.head * Vec3::Y, k as f32 / 6.);
                    let back = at - (0.12 + 0.04 * (k % 2) as f32) * Vec3::X;
                    ball(
                        s,
                        trim,
                        back,
                        Vec3::new(0.1, 0.09, 0.07 + 0.9 * self.head * 0.5),
                    );
                }
            }
            Humps(n) => {
                for k in 0..n {
                    let u = 0.7 * ((k as f32 + 0.5) / n as f32 - 0.5) * 1.4;
                    ball(s, coat, self.skin(u, 0.), Vec3::new(0.17, 0.24, 0.15));
                }
            }
            Spots if s.near() => {
                for k in 0..12 {
                    let u = 1.5 * (chance(k) - 0.5);
                    let v = if k % 2 == 0 { 1. } else { -1. } * (0.4 + 1.1 * chance(k + 20));
                    let size = 0.05 + 0.05 * chance(k + 7);
                    ball(
                        s,
                        trim,
                        self.skin(u, v),
                        Vec3::new(size, size, 0.02 + 0.3 * size),
                    );
                }
            }
            Stripes if s.near() => {
                for (k, pen) in PENS.into_iter().take(6).enumerate() {
                    let u = 0.28 * (k as f32 - 2.5);
                    let c = if trim == INK { INK } else { pen };
                    hoop(
                        s,
                        c,
                        self.middle + u * self.half.x * 1.1 * Vec3::X,
                        self.half,
                        u * 1.1,
                    );
                }
            }
            Tail(long) => {
                let root = self.middle - 0.92 * self.half.x * Vec3::X;
                let tip = root + long * Vec3::new(-0.7, 0.5, 0.12);
                s.rod(coat, root, tip, 0.05);
                ball(s, trim, tip, Vec3::splat(0.08));
            }
            Wings => {
                for side in [-1., 1.] {
                    let root = self.skin(0.1, 1.1 * side);
                    let mid = root + Vec3::new(-0.12, 0.2, 0.26 * side);
                    ball(s, trim, mid, Vec3::new(0.2, 0.3, 0.05));
                }
            }
            Spiders if s.near() => {
                for k in 0..5 {
                    let side = if k % 2 == 0 { 1. } else { -1. };
                    let at = self.skin(0.34 * (k as f32 - 2.), 0.9 * side);
                    ball(s, INK, at, Vec3::splat(0.055));
                    for leg in 0..4 {
                        let way = Vec2::from_angle(0.9 + 1.2 * leg as f32) * 0.13;
                        s.rod(INK, at, at + Vec3::new(way.x, way.y, 0.04 * side), 0.012);
                    }
                }
            }
            Shell => {
                let size = self.half * Vec3::new(0.95, 1.15, 1.4);
                ball(s, BROWN, self.middle + 0.12 * Vec3::Y, size);
            }
            Spikes => {
                for (k, c) in PENS.into_iter().enumerate() {
                    let foot = self.skin(0.26 * (k as f32 - 3.), 0.);
                    s.cone_at(c, foot - 0.04 * Vec3::Y, 0.07, 0.22);
                }
            }
            Saddle => {
                let at = self.skin(0., 0.);
                ball(s, trim, at, Vec3::new(0.24, 0.07, 0.8 * self.half.z));
            }
            _ => {}
        }
    }
}

/// A painted band round an ellipsoid's body, at `u` of its half length from the middle.
fn hoop(s: &mut Site, c: Colour, at: Vec3, half: Vec3, u: f32) {
    let r = (1. - u * u).max(0.04).sqrt() * 1.03;
    let n = s.steps(10, 6, 4);
    let part = s.m.part(c);
    for k in 0..n {
        let p = |k: usize, x: f32| {
            let a = radial(k, n) * r;
            at + Vec3::new(x, a.x * half.y, a.y * half.z)
        };
        let quad = [p(k, -0.035), p(k + 1, -0.035), p(k + 1, 0.035), p(k, 0.035)];
        face(part, &quad, 0.25 * quad.iter().sum::<Vec3>() - at);
    }
}

fn spider(s: &mut Site, up: Vec3, [coat, face_tone, web]: [Colour; 3], bits: &[Bit]) {
    let middle = up + 0.72 * Vec3::Y;
    ball(s, coat, middle, Vec3::new(0.42, 0.34, 0.36));
    let skull = middle + Vec3::new(0.52, 0.06, 0.);
    ball(s, face_tone, skull, Vec3::splat(0.2));
    eyes(s, skull, 0.22);
    for k in 0..8 {
        let side = if k % 2 == 0 { -1. } else { 1. };
        let x = 0.24 * ((k / 2) as f32 - 1.5);
        let knee = middle + Vec3::new(1.5 * x, 0.3, 0.52 * side);
        let sole = Vec3::new(2. * x, up.y + 0.04, 0.78 * side);
        let c = PENS[k % 7];
        s.rod(c, middle + Vec3::new(x, 0., 0.2 * side), knee, 0.045);
        s.rod(c, knee, sole, 0.04);
    }
    if bits.contains(&Spikes) && s.near() {
        for k in 0..9 {
            let a = Vec2::from_angle(0.7 * k as f32) * 0.2;
            let foot = middle + Vec3::new(a.x, 0.28, a.y);
            s.cone_at(PENS[k % 7], foot, 0.05, 0.2);
        }
    }
    // The web it stands on, in yellow cord.
    if s.near() {
        let n = 8;
        for ring in [0.4, 0.72] {
            for k in 0..n {
                let [a, b] =
                    [k, k + 1].map(|k| up + 0.05 * Vec3::Y + point(ring * radial(k, n), 0.));
                s.rod(web, a, b, 0.018);
            }
        }
    }
}

fn octopus(s: &mut Site, up: Vec3, [coat, spots, eye]: [Colour; 3], bits: &[Bit]) {
    let middle = up + 0.95 * Vec3::Y;
    ball(s, coat, middle, Vec3::new(0.36, 0.42, 0.34));
    eyes(s, middle, 0.36);
    for k in 0..8 {
        let way = radial(k, 8);
        let knee = middle + point(0.42 * way, -0.42);
        let sole = up + point((0.62 + 0.1 * (k % 3) as f32) * way, 0.06);
        s.rod(coat, middle + point(0.2 * way, -0.25), knee, 0.075);
        s.rod(coat, knee, sole, 0.055);
        if s.full() {
            ball(
                s,
                if k % 2 == 0 { spots } else { eye },
                sole,
                Vec3::splat(0.08),
            );
        }
    }
    if bits.contains(&Hat) {
        s.cone_at(BLUE, middle + 0.36 * Vec3::Y, 0.22, 0.4);
    }
}

fn snake(s: &mut Site, up: Vec3, [coat, face_tone, trim]: [Colour; 3], bits: &[Bit]) {
    // Up and down in waves, as a snake is drawn from the side.
    let n = s.steps(12, 8, 6);
    let at = |t: f32| {
        up + Vec3::new(
            1.5 * t - 0.8,
            0.52 + 0.3 * (9.4 * t).sin(),
            0.12 * (5. * t).cos(),
        )
    };
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| at(k as f32 / n as f32));
        let c = if bits.contains(&Stripes) && k % 2 == 0 {
            trim
        } else {
            coat
        };
        s.rod(c, a, b, 0.12);
        if k % 2 == 1 {
            ball(
                s,
                if bits.contains(&Spots) { trim } else { coat },
                a,
                Vec3::splat(0.15),
            );
        }
    }
    let skull = at(1.) + Vec3::new(0.1, 0.12, 0.);
    ball(s, face_tone, skull, Vec3::new(0.24, 0.17, 0.19));
    eyes(s, skull, 0.2);
    s.rod(RED, skull, skull + Vec3::new(0.44, -0.04, 0.), 0.02);
}

fn fish(s: &mut Site, up: Vec3, [coat, fin, trim]: [Colour; 3], bits: &[Bit]) {
    let middle = up + 0.78 * Vec3::Y;
    let half = Vec3::new(0.62, 0.38, 0.22);
    ball(s, coat, middle, half);
    eyes(s, middle + 0.3 * Vec3::X, 0.3);
    for (at, size) in [
        (Vec3::new(-0.78, 0.18, 0.), Vec3::new(0.2, 0.26, 0.05)),
        (Vec3::new(-0.78, -0.18, 0.), Vec3::new(0.2, 0.26, 0.05)),
        (Vec3::new(-0.05, 0.44, 0.), Vec3::new(0.26, 0.18, 0.04)),
        (Vec3::new(0.05, -0.1, 0.26), Vec3::new(0.18, 0.1, 0.08)),
        (Vec3::new(0.05, -0.1, -0.26), Vec3::new(0.18, 0.1, 0.08)),
    ] {
        ball(s, fin, middle + at, size);
    }
    if bits.contains(&Stripes) && s.near() {
        for k in 0..4 {
            let u = -0.6 + 0.3 * k as f32;
            hoop(s, trim, middle + u * half.x * Vec3::X, half, u);
        }
    }
    if bits.contains(&Teeth) && s.near() {
        for k in 0..5 {
            let tooth = middle + Vec3::new(0.56, -0.1, 0.05 * (k as f32 - 2.));
            s.block_at(WHITE, tooth, Vec3::new(0.09, 0.09, 0.04));
        }
    }
    s.rod(trim, up, middle, 0.05);
}

fn caterpillar(s: &mut Site, up: Vec3, [coat, face_tone, feet]: [Colour; 3]) {
    for (k, pen) in PENS.into_iter().take(6).enumerate() {
        let x = -0.72 + 0.27 * k as f32;
        let at = up + Vec3::new(x, 0.42 + 0.09 * (k % 2) as f32, 0.);
        ball(s, if k % 2 == 0 { coat } else { pen }, at, Vec3::splat(0.2));
        for side in [-0.12, 0.12] {
            s.rod(
                feet,
                at + side * Vec3::Z,
                Vec3::new(x, up.y, 1.4 * side),
                0.035,
            );
        }
    }
    let skull = up + Vec3::new(0.86, 0.72, 0.);
    ball(s, face_tone, skull, Vec3::splat(0.25));
    eyes(s, skull, 0.26);
    for side in [-0.1, 0.1] {
        let tip = skull + Vec3::new(0.05, 0.5, 1.6 * side);
        s.rod(feet, skull + side * Vec3::Z, tip, 0.02);
        ball(s, RED, tip, Vec3::splat(0.05));
    }
}

impl Site<'_> {
    /// A box with no collider, for something as small as a tooth.
    fn block_at(&mut self, c: Colour, at: Vec3, size: Vec3) {
        timefly_landmarks_kit::parts::block(self.m.part(c), at - 0.5 * size, at + 0.5 * size);
    }

    /// A small spike that points up.
    fn cone_at(&mut self, c: Colour, foot: Vec3, r: f32, high: f32) {
        let n = self.steps(5, 4, 3);
        let tip = foot + high * Vec3::Y;
        let part = self.m.part(c);
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| foot + point(r * radial(k, n), 0.));
            face(part, &[a, b, tip], 0.5 * (a + b) - foot + 0.3 * Vec3::Y);
        }
    }
}
