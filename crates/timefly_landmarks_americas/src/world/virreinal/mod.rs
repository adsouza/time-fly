//! Churches and towns of New Spain, and the parts that they're made of: bell towers in tiers, domes with
//! tiles on, and front doors with far too much carving round them. Every church looks along `-x`, with its
//! altar at `+x`.
use super::*;

mod campeche;
mod guanajuato;
mod huejotzingo;
mod jalpan;
mod morelia;
mod puebla;
mod queretaro;
mod san_miguel;
mod tlacotalpan;
mod zacatecas;

pub(super) const PANE: Colour = [52, 60, 74];
pub(super) const OAK: Colour = [98, 70, 50];
pub(super) const ROSA: Colour = [206, 150, 128];
pub(super) const LIME: Colour = [236, 230, 214];
pub(super) const PAVING: Colour = [176, 168, 156];
pub(super) const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "puebla-cathedral" => puebla::cathedral(s),
        "guanajuato-basilica" => guanajuato::basilica(s),
        "morelia-cathedral" => morelia::cathedral(s),
        "zacatecas-cathedral" => zacatecas::cathedral(s),
        "queretaro-aqueduct" => queretaro::aqueduct(s),
        "campeche-land-gate" => campeche::gate(s),
        "tlacotalpan-churches" => tlacotalpan::square(s),
        "san-miguel-parroquia" => san_miguel::parish(s),
        "jalpan-mission" => jalpan::mission(s),
        "huejotzingo-friary" => huejotzingo::friary(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// A flat pane on a wall that looks along `out`, from the middle of its foot.
pub(super) fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
    let across = 0.5 * wide * point(out.perp(), 0.);
    let base = at + 0.05 * point(out, 0.);
    let up = high * Vec3::Y;
    face(
        s.m.part(c),
        &[
            base - across,
            base + across,
            base + across + up,
            base - across + up,
        ],
        point(out, 0.),
    );
}

/// People, each in one of five colours.
pub(super) fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [232, 226, 210],
        [176, 72, 62],
        [70, 96, 140],
        [214, 160, 74],
        [110, 124, 88],
    ];
    if !s.near() {
        return;
    }
    for (i, &(x, z)) in all.iter().enumerate() {
        s.figure(
            COATS[i % 5],
            Vec2::new(x, z),
            lo,
            1.6 + 0.05 * (i % 3) as f32,
        );
    }
}

/// Clipped laurels, which every square in Mexico has.
pub(super) fn laurel(s: &mut Site, p: Vec2, h: f32) {
    s.post([112, 92, 74], p, &[(0.22, 0.), (0.18, 0.5 * h)], 5);
    let r = 0.36 * h;
    s.post(
        [74, 106, 62],
        p,
        &[
            (0.8 * r, 0.42 * h),
            (r, 0.6 * h),
            (0.9 * r, 0.88 * h),
            (0., h),
        ],
        s.steps(8, 6, 4),
    );
}

/// One storey of bells: half its width, its height and how many arches it has on a side.
#[derive(Clone, Copy)]
pub(super) struct Tier(pub f32, pub f32, pub usize);

/// A bell tower: a plain foot, storeys with bells in and a small dome.
pub(super) struct Tower<'a> {
    pub at: Vec2,
    pub half: f32,
    pub foot: f32,
    pub wall: Colour,
    pub trim: Colour,
    pub tiers: &'a [Tier],
    pub bells: bool,
    /// The dome's colour and rise.
    pub cap: (Colour, f32),
}

impl Tower<'_> {
    /// Draws it, and gives the height of the top of its cross.
    pub fn build(&self, s: &mut Site) -> f32 {
        let Tower {
            at: p,
            half,
            foot,
            wall,
            trim,
            tiers,
            cap,
            bells,
        } = *self;
        s.block(wall, [p.x, p.y, 2. * half, 2. * half], 0., foot);
        cornice(s, trim, [p.x, p.y, 2. * half, 2. * half], foot);
        let mut y = foot + 0.6;
        let mut last = half;
        for &Tier(h, high, n) in tiers {
            belfry(s, [wall, trim], p, [h, y, high], n, bells);
            y += high + 0.6;
            last = h;
        }
        let r = 0.86 * last;
        s.post(trim, p, &[(r, y), (r, y + 0.25 * cap.1)], 8);
        s.dome_on(cap.0, [p.x, p.y], y + 0.25 * cap.1, r, 0.75 * cap.1);
        y += cap.1;
        s.post(
            trim,
            p,
            &[
                (0.3 * r, y - 0.1 * r),
                (0.28 * r, y + 0.5 * r),
                (0.36 * r, y + 0.55 * r),
                (0., y + 0.95 * r),
            ],
            6,
        );
        cross(s, p, y + 0.9 * r, 0.7 * r)
    }
}

/// A storey for bells, dark inside, with columns at its corners.
fn belfry(
    s: &mut Site,
    [wall, trim]: [Colour; 2],
    p: Vec2,
    [h, y, high]: [f32; 3],
    n: usize,
    bells: bool,
) {
    s.block(wall, [p.x, p.y, 2. * h, 2. * h], y - 0.1, y + high);
    cornice(s, trim, [p.x, p.y, 2. * h, 2. * h], y + high);
    let step = 2. * (h - 0.6) / n as f32;
    for v in SIDES {
        for i in 0..n {
            let t = (i as f32 - 0.5 * (n as f32 - 1.)) * step;
            let q = p + h * v + t * v.perp();
            s.light(
                DARK,
                point(q, y + 0.12 * high),
                v,
                [0.52 * step, 0.7 * high],
                false,
            );
            if bells && s.near() {
                let bell = q - 0.1 * v;
                s.post(
                    [150, 116, 66],
                    bell + 0.25 * v,
                    &[
                        (0.16 * step, y + 0.42 * high),
                        (0.09 * step, y + 0.62 * high),
                        (0., y + 0.64 * high),
                    ],
                    6,
                );
            }
        }
        if s.near() {
            for i in 0..=n {
                let t = (i as f32 - 0.5 * n as f32) * step;
                let q = p + (h + 0.12) * v + t * v.perp();
                s.post(
                    trim,
                    q,
                    &[(0.09 * step, y), (0.07 * step, y + 0.92 * high)],
                    6,
                );
            }
        }
    }
}

/// A moulding round the top of a block.
pub(super) fn cornice(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32) {
    s.block(c, [x, z, l + 0.7, w + 0.7], y - 0.1, y + 0.35);
    s.block(c, [x, z, l + 1.2, w + 1.2], y + 0.3, y + 0.65);
}

/// A cross that can be seen from all round; gives its top.
pub(super) fn cross(s: &mut Site, p: Vec2, y: f32, h: f32) -> f32 {
    let r = 0.05 * h;
    s.rod(DARK, point(p, y), point(p, y + h), r);
    for v in [Vec2::X, Vec2::Y] {
        s.rod(
            DARK,
            point(p - 0.28 * h * v, y + 0.68 * h),
            point(p + 0.28 * h * v, y + 0.68 * h),
            r,
        );
    }
    y + h
}

/// A dome over the crossing: an eight-sided drum with a window on each side, the dome, and a lantern.
pub(super) fn dome(
    s: &mut Site,
    [drum, tile]: [Colour; 2],
    p: Vec2,
    r: f32,
    [lo, high, rise]: [f32; 3],
) {
    let ring: Vec<Vec2> = (0..8)
        .map(|i| p + 1.06 * r * Vec2::from_angle((i as f32 + 0.5) * PI / 4.))
        .collect();
    s.polygon(drum, &ring, lo, lo + high);
    for i in 0..8 {
        let v = Vec2::from_angle(i as f32 * PI / 4.);
        s.light(
            PANE,
            point(p + 0.985 * r * v, lo + 0.2 * high),
            v,
            [0.24 * r, 0.6 * high],
            false,
        );
        if s.near() {
            let q = p + 1.07 * r * Vec2::from_angle((i as f32 + 0.5) * PI / 4.);
            s.post(
                tone(drum, 14),
                q,
                &[(0.07 * r, lo), (0.06 * r, lo + high)],
                6,
            );
        }
    }
    let top = lo + high;
    let brim: Vec<Vec2> = ring.iter().map(|q| p + 1.06 * (*q - p)).collect();
    s.polygon(tone(drum, 14), &brim, top - 0.1, top + 0.5);
    s.dome_on(tile, [p.x, p.y], top + 0.4, r, rise);
    if s.near() {
        for i in 0..8 {
            let v = Vec2::from_angle((i as f32 + 0.5) * PI / 4.);
            for k in 0..5 {
                let [a, b] = [0.3 * k as f32, 0.3 * (k + 1) as f32];
                let at = |t: f32| {
                    point(
                        p + 1.01 * r * t.cos() * v,
                        top + 0.45 + 1.01 * rise * t.sin(),
                    )
                };
                s.rod(tone(drum, 14), at(a), at(b), 0.025 * r);
            }
        }
    }
    let y = top + 0.3 + rise;
    s.post(
        drum,
        p,
        &[
            (0.22 * r, y - 0.3),
            (0.2 * r, y + 0.34 * r),
            (0.27 * r, y + 0.38 * r),
        ],
        8,
    );
    s.dome_on(tile, [p.x, p.y], y + 0.36 * r, 0.24 * r, 0.24 * r);
    cross(s, p, y + 0.58 * r, 0.3 * r);
}

/// A church's front door and what's round it, on the wall at `x`: storeys of columns with saints between.
/// `wide` is half its width; `rows` are the storeys' tops.
pub(super) struct Front<'a> {
    pub x: f32,
    pub z: f32,
    pub wide: f32,
    pub rows: &'a [f32],
    pub stone: Colour,
    /// Columns on each side of the door.
    pub columns: usize,
}

impl Front<'_> {
    pub fn build(&self, s: &mut Site) {
        let Front {
            x,
            z,
            wide,
            rows,
            stone,
            columns,
        } = *self;
        let light = tone(stone, 16);
        let out = Vec2::NEG_X;
        let mut lo = 0.6;
        for (k, &hi) in rows.iter().enumerate() {
            let w = wide * (1. - 0.12 * k as f32);
            s.block(stone, [x - 0.35, z, 0.8, 2. * w], lo - 0.1, hi);
            s.block(light, [x - 0.7, z, 1.3, 2. * w + 0.5], hi - 0.35, hi + 0.15);
            let h = hi - lo;
            let gap = if k == 0 { 0.34 * w } else { 0.28 * w };
            if k == 0 {
                s.light(
                    light,
                    Vec3::new(x - 0.76, lo, z),
                    out,
                    [1.5 * gap, 0.82 * h],
                    false,
                );
                s.light(
                    OAK,
                    Vec3::new(x - 0.82, lo, z),
                    out,
                    [1.2 * gap, 0.74 * h],
                    false,
                );
            } else {
                s.light(
                    light,
                    Vec3::new(x - 0.76, lo + 0.14 * h, z),
                    out,
                    [1.2 * gap, 0.66 * h],
                    false,
                );
                s.light(
                    PANE,
                    Vec3::new(x - 0.82, lo + 0.18 * h, z),
                    out,
                    [0.9 * gap, 0.58 * h],
                    false,
                );
            }
            for side in [-1., 1.] {
                for i in 0..columns {
                    let t = gap + (w - gap) * (i as f32 + 0.5) / columns as f32;
                    let c = z + side * t;
                    if s.near() {
                        let r = (0.045 * h).min(0.12 * (w - gap));
                        s.post(
                            light,
                            Vec2::new(x - 1., c),
                            &[
                                (1.4 * r, lo),
                                (r, lo + 0.1 * h),
                                (0.85 * r, hi - 0.6),
                                (1.4 * r, hi - 0.35),
                            ],
                            7,
                        );
                    }
                    if i + 1 < columns && s.full() {
                        let q = z + side * (t + 0.5 * (w - gap) / columns as f32);
                        s.light(
                            tone(stone, -50),
                            Vec3::new(x - 0.76, lo + 0.3 * h, q),
                            out,
                            [0.3 * (w - gap) / columns as f32, 0.42 * h],
                            false,
                        );
                        s.figure(light, Vec2::new(x - 0.95, q), lo + 0.3 * h, 0.32 * h);
                    }
                }
            }
            lo = hi + 0.1;
        }
        // The top curls up to a point with a cross on.
        let w = wide * (1. - 0.12 * rows.len() as f32);
        for (k, t) in [1., 0.66, 0.34].into_iter().enumerate() {
            s.block(
                stone,
                [x - 0.35, z, 0.8, 2. * w * t],
                lo - 0.1 + 0.32 * w * k as f32,
                lo + 0.32 * w * (k + 1) as f32,
            );
        }
        cross(s, Vec2::new(x - 0.3, z), lo + 0.94 * w, 0.4 * w);
    }
}

/// The body of a church: walls, a moulding, a low round roof and a row of high windows on each side.
/// `run` is its ends along `x`; `half` its half width.
pub(super) fn body(
    s: &mut Site,
    [wall, trim]: [Colour; 2],
    run: [f32; 2],
    [z, half]: [f32; 2],
    high: f32,
) {
    let [a, b] = run;
    let c = [0.5 * (a + b), z, b - a, 2. * half];
    s.block(wall, c, 0., high);
    cornice(s, trim, c, high);
    s.ridged(
        tone(wall, -14),
        [c[0], z, b - a - 1., 2. * half - 1.6],
        high + 0.6,
        0.16 * half,
    );
    let n = ((b - a) / 9.).round().max(2.) as usize;
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for i in 0..n {
            let x = a + (b - a) * (i as f32 + 0.5) / n as f32;
            s.light(
                trim,
                Vec3::new(x, 0.6 * high, z + side * half),
                v,
                [2.2, 0.27 * high],
                false,
            );
            s.light(
                PANE,
                Vec3::new(x, 0.62 * high, z + side * (half + 0.05)),
                v,
                [1.5, 0.22 * high],
                false,
            );
        }
        for i in 1..n {
            let x = a + (b - a) * i as f32 / n as f32;
            s.block(
                wall,
                [x, z + side * (half + 0.5), 1.4, 1.2],
                0.,
                0.84 * high,
            );
        }
    }
}
