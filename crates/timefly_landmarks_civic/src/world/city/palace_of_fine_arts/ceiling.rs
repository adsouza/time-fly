//! The inside of the dome: ribs over the eight piers, a great panel between each two, and two
//! rings of coffers round the disc in the middle.
use super::*;
use crate::parts::{lathe_sides, shell_collide_round};

const RADIUS: f32 = 15.6;
const SPRINGING: f32 = 22.9;
const RISE: f32 = 13.6;

const GOLD: Colour = [172, 136, 96];
const PALE: Colour = [196, 190, 172];
const SUNK: Colour = [120, 132, 128];

/// The dome's inside, as a sheet: `u` metres along it from the bearing `turn`, and how far up it
/// (radians from its springing).
struct Sheet {
    centre: Vec2,
}

impl Sheet {
    fn at(&self, bearing: f32, climb: f32, inward: f32) -> Vec3 {
        let r = (RADIUS - inward) * climb.cos();
        let y = up(SPRINGING) + (RISE - inward) * climb.sin();
        point(self.centre + Vec2::from_angle(bearing) * r, y)
    }

    /// A patch of the ceiling about `[bearing, climb]`, its corners in metres from there.
    fn patch(&self, s: &mut Site, c: Colour, [bearing, climb]: [f32; 2], lift: f32, line: &[Vec2]) {
        let on = |p: Vec2| {
            let climb = climb + p.y / 14.6;
            self.at(bearing + p.x / (RADIUS * climb.cos()), climb, lift)
        };
        let mid = on(Vec2::ZERO);
        let inward = point(self.centre, up(SPRINGING)) - mid;
        let b = s.m.part(c);
        for (i, &p) in line.iter().enumerate() {
            face(b, &[mid, on(p), on(line[(i + 1) % line.len()])], inward);
        }
    }
}

/// A rectangle `2 * w` by `2 * h` with its corners cut by `cut`.
fn cut_corners(w: f32, h: f32, cut: f32) -> [Vec2; 8] {
    let (a, b) = (w - cut, h - cut);
    [
        v2(-a, -h),
        v2(a, -h),
        v2(w, -b),
        v2(w, b),
        v2(a, h),
        v2(-a, h),
        v2(-w, b),
        v2(-w, -b),
    ]
}

pub(super) fn draw(s: &mut Site, paint: &Paint, centre: Vec2, turn: f32) {
    let sheet = Sheet { centre };
    let rows = s.steps(10, 6, 4);
    let n = s.steps(48, 24, 12);
    let line: Vec<(f32, f32)> = (0..=rows)
        .rev()
        .map(|k| {
            let climb = PI / 2. * k as f32 / rows as f32;
            let r = if k == rows { 0. } else { RADIUS * climb.cos() };
            (r, up(SPRINGING) + RISE * climb.sin())
        })
        .collect();
    lathe_sides(s.m.round_part(GOLD), centre, &line, n, turn);
    for w in line.windows(2) {
        for k in 0..16 {
            let a = turn + k as f32 * TAU / 16.;
            let skin = |(r, y): (f32, f32)| (r, r + 1.5, y);
            let (hi, lo) = (skin(w[0]), skin(w[1]));
            let drawn = TAU / n as f32;
            shell_collide_round(&mut s.m, centre, [a, a + TAU / 16.], lo, hi, drawn);
        }
    }
    // The ledge under the dome.
    let ledge = [(15.7, 22.95), (14.8, 22.7), (14.8, 22.2), (16.3, 21.9)];
    let ledge = ledge.map(|(r, y)| (r, up(y)));
    lathe_sides(s.m.part(paint.trim), centre, &ledge, n, turn);
    if s.near() {
        panels(s, paint, &sheet, turn);
        lamps(s, paint, centre);
    }
}

fn panels(s: &mut Site, paint: &Paint, sheet: &Sheet, turn: f32) {
    let step = TAU / 8.;
    for k in 0..8 {
        let rib = turn + k as f32 * step;
        for (c, lift, w, h) in [(PALE, 0.05, 0.62, 4.1), (SUNK, 0.12, 0.34, 3.7)] {
            sheet.patch(s, c, [rib, 0.36], lift, &cut_corners(w, h, 0.12));
        }
        let between = rib + step / 2.;
        for (c, lift, w, h) in [
            (PALE, 0.05, 3.7, 3.9),
            (GOLD, 0.16, 3.3, 3.5),
            (PALE, 0.27, 3., 3.2),
        ] {
            sheet.patch(s, c, [between, 0.36], lift, &cut_corners(w, h, 1.1));
        }
    }
    if !s.full() {
        return;
    }
    for (climb, n, r) in [(0.84, 16, 1.5), (1.07, 16, 1.02)] {
        for k in (0..n).filter(|k| !paint.lost(*k)) {
            let bearing = turn + (k as f32 + 0.5) * TAU / n as f32;
            for (c, lift, r) in [(PALE, 0.05, r), (SUNK, 0.1, 0.68 * r)] {
                let line: Vec<Vec2> = (0..6).map(|i| radial(i, 6) * r).collect();
                sheet.patch(s, c, [bearing, climb], lift, &line);
            }
        }
    }
    let y = |inward: f32| up(SPRINGING) + RISE * 0.968 - inward;
    for (c, r, inward) in [(PALE, 3.9, 0.), (GOLD, 2.6, 0.06), (PALE, 2.2, 0.12)] {
        let disc: Vec<Vec3> = (0..24)
            .map(|k| point(sheet.centre + radial(k, 24) * r, y(inward)))
            .collect();
        face(s.m.part(c), &disc, Vec3::NEG_Y);
    }
}

/// Lamps on the ledge that light the dome at night, and one over the floor.
fn lamps(s: &mut Site, paint: &Paint, centre: Vec2) {
    let room = [
        point(centre - Vec2::splat(26.), -0.2),
        point(centre + Vec2::splat(26.), up(SPRINGING + RISE) + 0.5),
    ];
    let strength = if paint.age == Age::Ruin { 0.16 } else { 0.36 };
    let warm = Vec3::new(1., 0.86, 0.66) * strength;
    for k in 0..4 {
        let at = centre + radial(2 * k + 1, 8) * 9.5;
        s.m.light_in(warm, point(at, up(21.)), 24., room);
    }
    s.m.light_in(warm, point(centre, up(8.)), 26., room);
}
