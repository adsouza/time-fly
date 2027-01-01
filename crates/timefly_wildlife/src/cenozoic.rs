//! Representative fossil assemblages for the existing stops. Continent follows
//! the crust. Coordinates subdivide it into broad ranges, not fossil localities.
use super::*;
use Species::*;
use legs::{Make, Stand};

pub use timefly_core::fauna::cenozoic::{ALL, Species};
pub const BASE: usize = spinosaur::SPINOSAUR + 1;

/// Tail, nose, half-width and acceptable difference in ground height.
pub fn footprint(s: Species) -> (f32, f32, f32, f64) {
    match s {
        MammothBones => (-1.9, 4.25, 1.35, 0.08),
        HornedBones | BirdBones | CatBones => (-1.9, 2.3, 1.1, 0.075),
        GroundSloth => (-2.3, 1.55, 0.9, 0.14),
        Gastornis | TerrorBird | Kangaroo => (-1.85, 1.4, 0.55, 0.09),
        Smilodon | CaveLion | MarsupialLion => (-2.1, 1.62, 0.84, 0.09),
        Megalania => lizards::footprint(lizards::Lizard::Megalania),
        Gomphotherium => giants::footprint(s).expect("a giant"),
        s if s.family() => (-2.55, 4.8, 1.3, 0.16),
        _ => giants::footprint(s)
            .or_else(|| great_birds::footprint(s))
            .unwrap_or((-2.3, 2.85, 1.25, 0.13)),
    }
}

type Model = Vec<(Painted, Motion)>;
const IVORY: [u8; 3] = [226, 210, 168];
const DARK: [u8; 3] = [45, 34, 30];
pub fn curve(b: &mut Builder, points: &[Vec3], radius: f32, end: f32) {
    let step = (end - radius) / (points.len() - 1) as f32;
    for (i, p) in points.windows(2).enumerate() {
        taper(
            b,
            p[0],
            p[1],
            radius + i as f32 * step,
            radius + (i + 1) as f32 * step,
        );
    }
}
fn tusks(b: &mut Builder, s: Species, root: Vec3) {
    for side in [-1., 1.] {
        let p = |x, y, z: f32| root + Vec3::new(x, y, z * side);
        let path = match s {
            Deinotherium => vec![
                p(0., 0., 0.24),
                p(0.05, -0.47, 0.31),
                p(-0.22, -0.81, 0.36),
                p(-0.61, -0.97, 0.38),
            ],
            StraightTusk => vec![p(0., 0., 0.34), p(1.2, -0.58, 0.58), p(2.58, -0.85, 0.83)],
            // The stegodon's run side by side, so close that its trunk hung over one of them.
            Stegodon => vec![
                p(0., 0., 0.33),
                p(0.95, -0.62, 0.35),
                p(1.95, -0.86, 0.33),
                p(2.85, -0.68, 0.29),
            ],
            Mastodon => vec![
                p(0., 0., 0.32),
                p(0.73, -0.38, 0.5),
                p(1.36, -0.25, 0.57),
                p(1.78, 0.11, 0.55),
            ],
            // The southern mammoth's tusks sweep up without the later species' twist.
            EarlyMammoth => vec![
                p(0., 0., 0.35),
                p(0.8, -0.5, 0.6),
                p(1.6, -0.45, 0.82),
                p(2.2, 0.02, 0.86),
            ],
            // The steppe mammoth's are long and open.
            SteppeMammoth => vec![
                p(0., 0., 0.35),
                p(0.6, -0.55, 0.72),
                p(1.4, -0.78, 1.02),
                p(2.2, -0.6, 1.1),
                p(2.75, -0.08, 0.92),
                p(2.95, 0.5, 0.66),
            ],
            // The Columbian's spiral in until the tips cross.
            Columbian => vec![
                p(0., 0., 0.35),
                p(0.55, -0.51, 0.7),
                p(1.21, -0.72, 0.96),
                p(1.92, -0.55, 0.92),
                p(2.3, -0.05, 0.5),
                p(2.32, 0.5, -0.12),
            ],
            _ => vec![
                p(0., 0., 0.35),
                p(0.55, -0.51, 0.68),
                p(1.21, -0.72, 0.92),
                p(1.92, -0.61, 0.96),
                p(2.39, -0.15, 0.69),
                p(2.57, 0.54, 0.31),
            ],
        };
        curve(b, &path, 0.157, 0.012);
    }
}
fn elephant(s: Species) -> Model {
    let (mut hide, mut dark, mut ivory, mut trunk) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let mut skull = Builder::default();
    let shaggy = matches!(s, Woolly | Mastodon);
    let h = match s {
        SteppeMammoth | StraightTusk | Deinotherium => 2.68,
        Mastodon | EarlyMammoth => 1.91,
        _ => 2.27,
    };
    oval(
        &mut hide,
        Vec3::new(-0.23, h, 0.),
        Vec3::new(1.95, 1.26, 1.09),
    );
    oval(
        &mut hide,
        Vec3::new(0.61, h + 0.42, 0.),
        Vec3::new(0.96, 1.17, 0.97),
    );
    oval(
        &mut skull,
        Vec3::new(1.56, h + 0.42, 0.),
        Vec3::new(0.82, 0.98, 0.78),
    );
    if matches!(s, Woolly | SteppeMammoth | Columbian | EarlyMammoth) {
        // A mammoth's high domed skull and the hump over its shoulders, its back sloping
        // down to the hips.
        oval(
            &mut skull,
            Vec3::new(1.42, h + 1.22, 0.),
            Vec3::new(0.52, 0.5, 0.46),
        );
        oval(
            &mut hide,
            Vec3::new(0.42, h + 1.18, 0.),
            Vec3::new(0.78, 0.52, 0.72),
        );
    }
    let mut tail = Builder::default();
    let root = Vec3::new(-1.94, h, 0.);
    curve(
        &mut tail,
        &[
            root,
            Vec3::new(-2.26, h - 0.48, 0.),
            Vec3::new(-2.22, h - 1.34, 0.),
        ],
        0.084,
        0.042,
    );
    for side in [-1., 1.] {
        oval(
            &mut dark,
            Vec3::new(2.12, h + 0.48, 0.56 * side),
            Vec3::splat(0.078),
        );
        oval(
            &mut skull,
            Vec3::new(1.24, h + 0.43, 0.74 * side),
            Vec3::new(0.48, if shaggy { 0.54 } else { 0.81 }, 0.21),
        );
        if s == SteppeMammoth {
            // A short fringe along the flanks: less hair than the woolly mammoth's.
            for i in 0..10 {
                let x = i as f32 * 0.26 - 1.4;
                taper(
                    &mut hide,
                    Vec3::new(x, h - 0.5, side * 0.8),
                    Vec3::new(x - 0.1, h - 0.95, side * 0.78),
                    0.2,
                    0.07,
                );
            }
        }
        if shaggy {
            for i in 0..14 {
                let x = i as f32 * 0.19 - 1.48;
                taper(
                    &mut hide,
                    Vec3::new(x, h - 0.4, side * 0.72),
                    Vec3::new(x - 0.12, h - 1.23 - 0.08 * (i % 3) as f32, side * 0.72),
                    0.26,
                    0.085,
                );
            }
        }
    }
    let socket = Vec3::new(2.01, h - 0.07, 0.);
    tusks(&mut ivory, s, socket);
    let pivot = Vec3::new(2.08, h + 0.43, 0.);
    curve(
        &mut trunk,
        &[
            pivot,
            Vec3::new(2.46, h - 0.04, 0.),
            Vec3::new(2.58, h * 0.5, 0.),
            Vec3::new(2.59, 0.43, 0.),
            Vec3::new(2.87, 0.27, 0.),
            Vec3::new(3.09, 0.47, 0.),
        ],
        0.31,
        0.083,
    );
    let colour = match s {
        Woolly => [126, 74, 45],
        Mastodon => [87, 58, 43],
        SteppeMammoth => [145, 113, 88],
        Columbian => [153, 130, 109],
        Deinotherium => [107, 120, 112],
        Stegodon => [116, 104, 94],
        _ => [128, 122, 115],
    };
    let look = Motion::Head(Vec3::new(1.27, h + 0.42, 0.), Style::Elephant);
    let mut parts = vec![
        (painted(skull, colour), look),
        (painted(hide, colour), Motion::Still),
        (painted(dark, DARK), look),
        (painted(ivory, IVORY), Motion::Tusks(socket)),
        (painted(trunk, colour), Motion::Swing(pivot)),
        (painted(tail, colour), Motion::Swish(root, false)),
    ];
    let stand = Stand {
        make: Make::Pillars,
        shoulder: [0.92, h],
        hip: [-1.2, h - 0.06],
        wide: 0.52,
        astride: 0.56,
        thick: 0.31,
    };
    for leg in legs::four(&stand) {
        leg.onto(&mut parts, colour, [172, 160, 138]);
    }
    parts
}

/// The legs of a big bird of old: a runner's long and lean, a browser's stout.
fn bird_legs(parts: &mut Model, runner: bool, coat: [u8; 3]) {
    let at = |x, y, z| Vec3::new(x, y, z);
    let shanks = if runner {
        legs::Shanks {
            joints: [
                at(-0.14, 1.3, 0.19),
                at(0.12, 0.98, 0.21),
                at(-0.2, 0.56, 0.17),
                at(-0.02, 0., 0.13),
            ],
            girth: [0.17, 0.11, 0.055, 0.045],
            toes: &[[0.3, 0.], [0.24, -0.1], [0.24, 0.1]],
        }
    } else {
        legs::Shanks {
            joints: [
                at(-0.16, 1.02, 0.27),
                at(0.1, 0.72, 0.3),
                at(-0.2, 0.4, 0.27),
                at(-0.04, 0., 0.24),
            ],
            girth: [0.22, 0.14, 0.085, 0.07],
            toes: &[[0.36, 0.], [0.28, -0.13], [0.28, 0.13]],
        }
    };
    for leg in legs::two(&shanks) {
        leg.feathered(parts, coat, [120, 98, 72], DARK);
    }
}

fn upright(s: Species) -> Model {
    let (mut body, mut head, mut trim, mut limbs) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let bird = matches!(s, Gastornis | TerrorBird);
    let mut plume = Builder::default();
    let tall = s == GroundSloth;
    let h = if tall {
        1.73
    } else if s == TerrorBird {
        1.37
    } else {
        1.16
    };
    // A phorusrhacid was a lean, long-legged runner with a tall, narrow, hooked beak, where
    // Gastornis was a heavy, round-bodied browser.
    let runner = s == TerrorBird;
    let w = if tall {
        0.79
    } else if runner {
        0.29
    } else {
        0.41
    };
    oval(
        &mut body,
        Vec3::new(-0.18, h, 0.),
        if runner {
            Vec3::new(0.66, h * 0.36, w)
        } else {
            Vec3::new(w + 0.28, h * 0.62, w)
        },
    );
    let pivot = Vec3::new(if runner { 0.32 } else { 0.18 }, h + 0.2, 0.);
    let skull = if runner {
        Vec3::new(0.8, h * 1.62, 0.)
    } else {
        Vec3::new(0.65, h * 1.68, 0.)
    };
    taper(&mut head, pivot, skull, w * 0.76, w * 0.49);
    oval(&mut head, skull, Vec3::new(w * 0.67, w * 0.64, w * 0.59));
    if runner {
        let beak = skull + Vec3::X * 0.12;
        // Deep and flattened side to side, the tip hooked down.
        oval(
            &mut trim,
            beak + Vec3::new(0.2, -0.03, 0.),
            Vec3::new(0.26, 0.15, 0.075),
        );
        taper(
            &mut trim,
            beak + Vec3::new(0.38, 0.06, 0.),
            beak + Vec3::new(0.47, -0.17, 0.),
            0.07,
            0.008,
        );
    } else if bird {
        let beak = skull + Vec3::X * 0.17;
        taper(
            &mut trim,
            beak,
            beak + Vec3::new(0.42, -0.03, 0.),
            0.194,
            0.095,
        );
        taper(
            &mut trim,
            beak + Vec3::new(0.4, 0., 0.),
            beak + Vec3::new(0.42, -0.22, 0.),
            0.103,
            0.008,
        );
    } else {
        let snout = skull + Vec3::new(w * 0.62, -0.085, 0.);
        oval(&mut head, snout, Vec3::new(0.27, 0.16, 0.16));
        oval(&mut trim, snout + Vec3::X * 0.22, Vec3::splat(0.084));
        curve(
            &mut body,
            &[
                Vec3::new(-0.43, h, 0.),
                Vec3::new(-1., 0.51, 0.),
                Vec3::new(-2.15, 0.07, 0.),
            ],
            w * 0.63,
            0.056,
        );
    }
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(
            &mut trim,
            skull + at(0.116, 0.069, w * 0.53),
            Vec3::splat(0.05),
        );
        let foot = at(-0.2, 0.086, w * 0.74);
        let knee = at(0.23, h * 0.43, w * 0.72);
        let r = 0.31;
        // A bird's legs are jointed.
        let body = if bird { &mut plume } else { &mut body };
        oval(
            body,
            at(-0.16, h * 0.77, w * 0.64),
            if runner {
                Vec3::new(w * 0.8, h * 0.3, w * 0.45)
            } else {
                Vec3::new(w * 0.85, h * 0.49, w * 0.55)
            },
        );
        if !bird {
            taper(body, at(-0.02, h, w * 0.65), knee, r * 1.53, r);
            taper(body, knee, foot, r, r * 0.79);
            oval(body, foot + Vec3::X * 0.17, Vec3::new(0.37, 0.135, r));
        }
        if bird {
            // Small wings: a runner's were vestigial.
            if runner {
                oval(body, at(-0.1, h + 0.04, 0.26), Vec3::new(0.24, 0.15, 0.08));
            } else {
                oval(body, at(-0.21, h, 0.36), Vec3::new(0.39, 0.31, 0.13));
            }
        } else {
            curve(
                &mut limbs,
                &[
                    at(0.14, 2.21, 0.54),
                    at(0.61, 1.94, 0.7),
                    at(1.17, 2.72, 0.58),
                ],
                0.234,
                0.144,
            );
            for z in [0.48, 0.59, 0.7] {
                taper(
                    &mut limbs,
                    at(1.17, 2.72, z),
                    at(1.34, 2.98, z),
                    0.069,
                    0.007,
                );
            }
        }
    }
    let coat = match s {
        Gastornis => [79, 72, 64],
        TerrorBird => [112, 78, 57],
        _ => [118, 91, 63],
    };
    let nod = Motion::Nod(pivot, if bird { 0.86 } else { 0.18 });
    let mut parts = vec![
        (painted(body, coat), Motion::Still),
        (painted(head, coat), nod),
        (painted(trim, if bird { [203, 140, 46] } else { DARK }), nod),
    ];
    if !bird {
        parts.push((painted(limbs, coat), Motion::Forelimbs(pivot)));
    } else {
        parts.push((painted(plume, coat), Motion::Still));
        bird_legs(&mut parts, runner, coat);
    }
    parts
}

fn sleeper(s: Species) -> Model {
    let (mut fur, mut dark, mut teeth) =
        (Builder::default(), Builder::default(), Builder::default());
    let bear = s == CaveBear;
    let h = if bear { 0.79 } else { 0.51 };
    let r = h * 0.93;
    oval(&mut fur, Vec3::new(-0.21, h, 0.), Vec3::new(1.27, h, r));
    oval(
        &mut fur,
        Vec3::new(0.68, h, 0.),
        Vec3::new(0.59, h * 1.1, r),
    );
    if s == MarsupialLion {
        for x in [-0.94, -0.69, -0.44, -0.19, 0.06] {
            oval(
                &mut dark,
                Vec3::new(x, h + 0.15, 0.),
                Vec3::new(0.059, 0.37, 0.44),
            );
        }
    }
    let stripes = dark;
    let mut eyes = Builder::default();
    let mut dark = Builder::default();
    let mut skull = Builder::default();
    let face = Vec3::new(1.04, h * 0.92, 0.);
    oval(&mut skull, face, Vec3::new(0.4, 0.381, 0.39));
    oval(
        &mut skull,
        face + Vec3::new(0.27, -0.1, 0.),
        Vec3::new(0.23, 0.17, 0.28),
    );
    oval(
        &mut dark,
        face + Vec3::new(0.47, -0.053, 0.),
        Vec3::new(0.082, 0.063, 0.114),
    );
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        oval(
            &mut skull,
            face + at(-0.135, 0.29, 0.23),
            Vec3::new(0.115, 0.145, 0.102),
        );
        oval(&mut eyes, face + at(0.21, 0.06, 0.319), Vec3::splat(0.052));
        dark.prism(
            face + at(0.15, 0.068, 0.355),
            face + at(0.29, 0.035, 0.265),
            0.02,
        );
        oval(
            &mut fur,
            at(-0.66, h * 0.68, r * 0.76),
            Vec3::new(0.566, h * 0.68, 0.266),
        );
        oval(&mut fur, at(0.84, 0.154, 0.34), Vec3::new(0.72, 0.18, 0.18));
        if s == Smilodon {
            taper(
                &mut teeth,
                face + at(0.33, -0.081, 0.24),
                face + at(0.27, -0.389, 0.221),
                0.06,
                0.009,
            );
        }
    }
    if !bear {
        curve(
            &mut fur,
            &[
                Vec3::new(-1.19, h, 0.),
                Vec3::new(-1.56, 0.18, 0.18),
                Vec3::new(-1.77, 0.08, 0.48),
            ],
            0.1,
            0.046,
        );
    }
    let coat = match s {
        CaveBear => [79, 57, 42],
        MarsupialLion => [148, 126, 87],
        CaveLion => [191, 151, 91],
        _ => [185, 121, 58],
    };
    let look = Motion::Head(face - Vec3::X * 0.19, Style::Sleeper);
    let mut parts = vec![
        (
            painted(eyes, [217, 156, 66]),
            Motion::Wake(face + Vec3::new(0.21, 0.06, 0.)),
        ),
        (painted(skull, coat), look),
        (painted(fur, coat), Motion::Breathe),
        (painted(dark, DARK), look),
    ];
    if s == Smilodon {
        parts.push((painted(teeth, IVORY), look));
    }
    if !stripes.is_empty() {
        parts.push((painted(stripes, DARK), Motion::Breathe));
    }
    parts
}

/// The legs of a beast `w` broad whose back is `h` high (m), on hooves if it isn't as heavy as a
/// rhinoceros or a bear; `lean` for a deer's.
fn beast_legs(parts: &mut Model, s: Species, [h, w]: [f32; 2], lean: bool, coat: [u8; 3]) {
    let stand = Stand {
        make: match s {
            Megacerops | Rhino | Glyptodont => Make::Pillars,
            Diprotodon | Moropus => Make::Soles,
            _ => Make::Hooves,
        },
        shoulder: [0.76, h],
        hip: [-0.93, h],
        wide: 0.5 * w,
        astride: 0.52 * w,
        thick: if lean { 0.092 } else { 0.2 * w },
    };
    let nail = if stand.make == Make::Hooves {
        [58, 48, 42]
    } else {
        [150, 138, 118]
    };
    for leg in legs::four(&stand) {
        leg.onto(parts, coat, nail);
    }
}

fn horns(b: &mut Builder, s: Species, root: Vec3) {
    for side in [-1., 1.] {
        let p = |x, y, z: f32| root + Vec3::new(x, y, z * side);
        let path = match s {
            // The giant buffalo's (Pelorovis): out wide, then down and forward.
            Buffalo => [
                p(0., 0., 0.19),
                p(-0.06, 0.08, 0.8),
                p(0.05, -0.22, 1.45),
                p(0.38, -0.5, 1.4),
            ],
            // The aurochs's lyre: out, forward and up.
            Aurochs => [
                p(0., 0., 0.19),
                p(0.08, 0.06, 0.6),
                p(0.42, 0.3, 0.78),
                p(0.55, 0.72, 0.58),
            ],
            // The bison's: short, out and up.
            _ => [
                p(0., 0., 0.19),
                p(-0.08, 0.11, 0.4),
                p(0.09, 0.24, 0.59),
                p(0.32, 0.61, 0.55),
            ],
        };
        curve(b, &path, 0.118, 0.018);
    }
}
fn beast_spec(s: Species) -> (f32, f32, [u8; 3]) {
    match s {
        Megacerops => (1.77, 0.88, [128, 112, 97]),
        Daeodon => (1.31, 0.62, [147, 88, 62]),
        Moropus => (1.52, 0.62, [159, 121, 79]),
        Rhino => (1.32, 0.82, [114, 80, 54]),
        GiantDeer => (1.45, 0.48, [140, 88, 43]),
        Diprotodon => (1.18, 0.86, [162, 133, 104]),
        Glyptodont => (0.74, 0.85, [140, 109, 79]),
        Bison => (1.36, 0.65, [81, 57, 38]),
        Buffalo => (1.47, 0.69, [84, 70, 58]),
        // A bull: tall and leggy, nearly black.
        Aurochs => (1.5, 0.53, [46, 36, 31]),
        _ => unreachable!(),
    }
}

fn beast_shell(body: &mut Builder, h: f32, w: f32) {
    for i in -5..=5 {
        for j in -3..=3 {
            let x = i as f32 * 0.23;
            let z = j as f32 * 0.204;
            let q = 1. - (x / 1.41).powi(2) - (z / w).powi(2);
            if q > 0.02 {
                oval(
                    body,
                    Vec3::new(x - 0.16, h + w * 1.11 * q.sqrt(), z),
                    Vec3::new(0.147, 0.076, 0.127),
                );
            }
        }
    }
}

fn beast_face_pos(s: Species, h: f32, shell: bool, lean: bool) -> Vec3 {
    Vec3::new(
        if shell { 1.42 } else { 1.59 },
        if lean {
            h + 0.71
        } else if shell {
            0.46
        } else if s == Bison {
            // Carried low under the hump.
            h - 0.4
        } else {
            h - 0.13
        },
        0.,
    )
}

fn beast_headgear(
    trim: &mut Builder,
    s: Species,
    _face: Vec3,
    nose: Vec3,
    side: f32,
    p: impl Fn(f32, f32, f32) -> Vec3,
) {
    match s {
        GiantDeer => {
            let a = p(-0.1, 0.22, 0.1);
            let c = p(-0.56, 1.21, 1.71);
            curve(trim, &[a, p(-0.29, 0.58, 0.53), c], 0.089, 0.038);
            // A broad palm with uneven tines fanning out from its rim.
            let base = p(-0.29, 0.58, 0.53);
            let mut last = base;
            for i in 1..=6 {
                let t = i as f32 / 6.;
                let edge = base.lerp(c, t);
                let rim = edge + Vec3::new(0.15, 0.35 * (t * std::f32::consts::PI).sin(), 0.);
                let hub = base.lerp(c, 0.48) + Vec3::Y * 0.015;
                trim.add(&[hub, last, rim], &[[0, 1, 2], [2, 1, 0]]);
                let reach = 0.23 + 0.14 * (t * 7.).sin().abs();
                taper(
                    trim,
                    rim,
                    rim + Vec3::new(0.24 - t * 0.3, reach, side * (t - 0.38) * 0.44),
                    0.071,
                    0.009,
                );
                last = rim;
            }
            taper(trim, base, p(0.36, 0.78, 0.6), 0.071, 0.01);
        }
        Megacerops => taper(trim, p(0.42, 0.01, 0.052), p(0.54, 0.48, 0.27), 0.17, 0.048),
        Daeodon | Diprotodon => taper(
            trim,
            nose + Vec3::new(0., -0.1, 0.13 * side),
            nose + Vec3::new(0.12, if s == Daeodon { 0.14 } else { -0.24 }, 0.17 * side),
            0.058,
            0.012,
        ),
        _ => {}
    }
}

#[expect(clippy::too_many_arguments, reason = "extracted internal builder step")]
fn beast_coat(
    s: Species,
    h: f32,
    w: f32,
    face: Vec3,
    nose: Vec3,
    size: f32,
    wool: &mut Builder,
    wool_head: &mut Builder,
    pale: &mut Builder,
    pale_head: &mut Builder,
) {
    if s == Bison {
        // Shaggy forequarters, a woolly cap and the beard.
        oval(
            wool,
            Vec3::new(0.55, h + 0.1, 0.),
            Vec3::new(0.85, w * 1.32, w * 1.16),
        );
        oval(
            wool_head,
            face + Vec3::new(-0.08, 0.2, 0.),
            Vec3::splat(0.4),
        );
        oval(
            wool_head,
            face + Vec3::new(0.25, -0.48, 0.),
            Vec3::new(0.22, 0.3, 0.16),
        );
    }
    if s == Aurochs {
        // The pale muzzle ring and the eel stripe down the back.
        oval(
            pale_head,
            nose + Vec3::X * 0.02,
            Vec3::new(0.14, size * 0.6, size * 0.7),
        );
        // Along the top of the body's oval, just under its surface.
        let back = |x: f32| {
            let t = ((x + 0.16) / 1.41).clamp(-1., 1.);
            Vec3::new(x, h + w * 1.11 * (1. - t * t).sqrt() - 0.015, 0.)
        };
        curve(pale, &[back(0.6), back(-0.16), back(-1.0)], 0.05, 0.04);
    }
}

fn beast_nod(s: Species, pivot: Vec3, lean: bool, shell: bool) -> Motion {
    let amp = if s == GiantDeer {
        1.24
    } else if lean {
        0.73
    } else if shell {
        0.19
    } else {
        0.5
    };
    Motion::Nod(pivot, amp)
}

fn beast(s: Species) -> Model {
    let (mut body, mut head, mut marks, mut trim) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let (h, w, coat) = beast_spec(s);
    let shell = s == Glyptodont;
    let lean = matches!(s, GiantDeer | Moropus);
    oval(
        &mut body,
        Vec3::new(-0.16, h, 0.),
        Vec3::new(1.41, w * 1.11, w),
    );
    if matches!(s, Bison | Daeodon | Rhino | Moropus) {
        oval(
            &mut body,
            Vec3::new(0.61, h + 0.27, 0.),
            Vec3::new(0.73, w * 1.25, w * 1.09),
        );
    }
    if shell {
        beast_shell(&mut body, h, w);
    }
    // A hanging tail swishes at the flies; a glyptodont's armoured club lies still.
    let mut tail = Builder::default();
    let root = Vec3::new(-1.34, h, 0.);
    curve(
        if shell { &mut body } else { &mut tail },
        &[
            root,
            Vec3::new(-1.65, h * 0.5, 0.),
            Vec3::new(if shell { -2.22 } else { -1.64 }, 0.19, 0.),
        ],
        if shell { 0.21 } else { 0.062 },
        0.041,
    );
    let pivot = Vec3::new(0.78, h, 0.);
    let face = beast_face_pos(s, h, shell, lean);
    taper(&mut head, pivot, face, w * 0.84, w * 0.48);
    let size = if lean || shell { 0.282 } else { 0.421 };
    oval(&mut head, face, Vec3::new(size * 1.14, size * 1.14, size));
    let nose = face
        + Vec3::new(
            if s == Daeodon { 0.81 } else { size * 1.46 },
            -size * 0.55,
            0.,
        );
    taper(&mut head, face, nose, size * 0.92, size * 0.64);
    oval(&mut marks, nose, Vec3::new(0.119, size * 0.55, size * 0.65));
    for side in [-1., 1.] {
        let p = |x, y, z: f32| face + Vec3::new(x, y, z * side);
        oval(
            &mut marks,
            p(size * 0.38, size * 0.16, size * 0.931),
            Vec3::splat(0.054),
        );
        if !shell {
            taper(
                &mut head,
                p(-0.1, size * 0.6, size * 0.53),
                p(-0.25, size * 1.16, size * 1.12),
                0.105,
                0.038,
            );
        }
        beast_headgear(&mut trim, s, face, nose, side, p);
    }
    if s == Rhino {
        taper(
            &mut trim,
            nose + Vec3::Y * 0.11,
            nose + Vec3::new(0.48, 1.15, 0.),
            0.173,
            0.012,
        );
        taper(
            &mut trim,
            face + Vec3::new(0.26, 0.19, 0.),
            face + Vec3::new(0.29, 0.68, 0.),
            0.142,
            0.012,
        );
    }
    if matches!(s, Bison | Buffalo | Aurochs) {
        horns(&mut trim, s, face + Vec3::Y * 0.24);
    }
    // Hair and pale patches on the body (still) and on the head (nodding with it).
    let (mut wool, mut wool_head) = (Builder::default(), Builder::default());
    let (mut pale, mut pale_head) = (Builder::default(), Builder::default());
    beast_coat(
        s,
        h,
        w,
        face,
        nose,
        size,
        &mut wool,
        &mut wool_head,
        &mut pale,
        &mut pale_head,
    );
    let nod = beast_nod(s, pivot, lean, shell);
    let mut parts = vec![
        (painted(body, coat), Motion::Still),
        (painted(head, coat), nod),
        (painted(marks, DARK), nod),
    ];
    beast_legs(&mut parts, s, [h, w], lean, coat);
    if !tail.is_empty() {
        parts.push((painted(tail, coat), Motion::Swish(root, false)));
    }
    if !trim.is_empty() {
        parts.push((painted(trim, IVORY), nod));
    }
    for (b, colour, motion) in [
        (wool, [58, 40, 27], Motion::Still),
        (wool_head, [58, 40, 27], nod),
        (pale, [196, 172, 132], Motion::Still),
        (pale_head, [196, 172, 132], nod),
    ] {
        if !b.is_empty() {
            parts.push((painted(b, colour), motion));
        }
    }
    parts
}

/// A skeleton's trunk lying on its back: the spine from the tail tip to the neck, rib pairs
/// arching up from it between `back` and `front`, deepest just ahead of the middle, and (for a
/// mammal) two limb bones beside it, `limbs` times the base size.
struct Cage {
    tail: f32,
    back: f32,
    front: f32,
    neck: f32,
    pairs: usize,
    depth: f32,
    rib: f32,
    spine: f32,
    limbs: f32,
}

impl Cage {
    /// Where rib `i` of the pair on `side` is after `j` of its five segments.
    fn rib_point(&self, i: usize, j: usize, side: f32) -> Vec3 {
        let u = i as f32 / (self.pairs - 1) as f32;
        let x = self.back + (self.front - self.back) * u;
        let r = self.depth * (1. - 0.36 * (2. * u - 1.2).powi(2));
        let (s, c) = (j as f32 * 0.51).sin_cos();
        Vec3::new(
            x - 0.14 * self.depth * s,
            0.1 + r * (1. - c) * 0.6,
            side * r * s,
        )
    }

    fn build(&self, b: &mut Builder) {
        let y = 0.04 + self.spine;
        b.prism(
            Vec3::new(self.tail, y * 0.8, 0.),
            Vec3::new(self.neck, y, 0.),
            self.spine,
        );
        for i in 0..self.pairs {
            for side in [-1., 1.] {
                for j in 1..=5 {
                    b.prism(
                        self.rib_point(i, j - 1, side),
                        self.rib_point(i, j, side),
                        self.rib,
                    );
                }
            }
        }
        if self.limbs <= 0. {
            return;
        }
        for (a, c) in [
            ([-1.3, 0.07, 0.6], [-0.4, 0.07, 1.1]),
            ([0.4, 0.07, -0.9], [1.6, 0.07, -0.56]),
        ] {
            let (a, c) = (Vec3::from(a) * self.limbs, Vec3::from(c) * self.limbs);
            let (a, c) = (a.with_y(0.07 * self.limbs), c.with_y(0.07 * self.limbs));
            b.prism(a, c, 0.065 * self.limbs);
            for p in [a, c] {
                b.prism(
                    p - Vec3::Z * 0.11 * self.limbs,
                    p + Vec3::Z * 0.11 * self.limbs,
                    0.11 * self.limbs,
                );
            }
        }
    }
}

/// Each skeleton's trunk: a mammoth's deep barrel, a cow's, a cat's long slim chest of many
/// ribs, and a bird's short cage of six thin pairs (no tail, no limb bones: [`bird_bones`]).
fn cage(s: Species) -> Cage {
    let (back, front, pairs, depth, rib, spine, limbs) = match s {
        MammothBones => (-1.35, 0.5, 10, 1.0, 0.062, 0.13, 1.15),
        HornedBones => (-0.95, 0.55, 9, 0.62, 0.04, 0.085, 1.0),
        CatBones => (-0.9, 0.5, 11, 0.44, 0.027, 0.06, 0.85),
        _ => (-0.42, 0.3, 6, 0.38, 0.024, 0.05, 0.),
    };
    Cage {
        tail: if s == BirdBones { -0.95 } else { -1.85 },
        back,
        front,
        neck: if s == BirdBones { 0.36 } else { front + 0.4 },
        pairs,
        depth,
        rib,
        spine,
        limbs,
    }
}

/// What makes a big bird's bones a bird's (Gastornis, the terror birds): a hook (uncinate
/// process) from each rib back over the next, the keeled breastbone the ribs meet, the
/// wishbone and coracoids at the shoulder, the fused hip plate (synsacrum) behind, a long
/// neck of vertebrae up to the skull at `skull`, and the long legs folded beside it.
fn bird_bones(b: &mut Builder, c: &Cage, skull: Vec3) {
    for i in 0..c.pairs - 1 {
        for side in [-1., 1.] {
            let p = c.rib_point(i, 2, side);
            let q = c.rib_point(i + 1, 2, side);
            b.prism(p, p.lerp(q, 0.8) + Vec3::Y * 0.02, c.rib * 0.8);
        }
    }
    let top = c.rib_point(c.pairs / 2, 5, 1.).y;
    let mid = (c.back + c.front) / 2. + 0.06;
    oval(
        b,
        Vec3::new(mid, top + 0.03, 0.),
        Vec3::new(0.42, 0.03, 0.24),
    );
    oval(
        b,
        Vec3::new(mid + 0.04, top + 0.15, 0.),
        Vec3::new(0.36, 0.14, 0.022),
    );
    for side in [-1., 1.] {
        let shoulder = Vec3::new(c.front + 0.02, 0.16, side * 0.2);
        b.prism(shoulder, Vec3::new(c.front + 0.1, 0.5, side * 0.03), 0.026);
        b.prism(shoulder, Vec3::new(mid + 0.38, top, side * 0.1), 0.03);
    }
    oval(b, Vec3::new(-0.72, 0.12, 0.), Vec3::new(0.34, 0.06, 0.2));
    // Neck: a vertebra at each of eight steps along a curve to the skull.
    let neck = [
        Vec3::new(c.neck, 0.12, 0.),
        Vec3::new(0.62, 0.22, 0.),
        Vec3::new(0.86, 0.38, 0.),
        skull - Vec3::new(0.3, 0.02, 0.),
    ];
    curve(b, &neck, 0.035, 0.032);
    for k in 0..8 {
        let t = (k as f32 + 0.5) / 8. * 3.;
        let (i, f) = ((t as usize).min(2), t.fract());
        let p = neck[i].lerp(neck[i + 1], f);
        let d = (neck[i + 1] - neck[i]).normalize() * 0.035;
        b.prism(p - d, p + d, 0.06);
    }
    // Legs folded forward beside the body: thigh, shank (tibiotarsus), foot bone and toes.
    for side in [-1., 1.] {
        let at = |x, z: f32| Vec3::new(x, 0.06, side * z);
        let (hip, knee, ankle, foot) = (
            at(-0.7, 0.24),
            at(-0.3, 0.62),
            at(0.55, 0.78),
            at(1.05, 0.6),
        );
        b.prism(hip, knee, 0.06);
        b.prism(knee, ankle, 0.045);
        b.prism(ankle, foot, 0.035);
        for toe in [-0.25f32, 0., 0.25] {
            let dir = Vec3::new(toe.cos(), 0., side * toe.sin());
            taper(b, foot, foot + dir * 0.26, 0.026, 0.01);
        }
    }
}

fn remains(s: Species) -> Model {
    let mut b = Builder::default();
    let trunk = cage(s);
    trunk.build(&mut b);
    let root = Vec3::new(1.29, if s == MammothBones { 0.83 } else { 0.36 }, 0.);
    let size = if s == MammothBones { 0.69 } else { 0.332 };
    oval(&mut b, root, Vec3::splat(size));
    for side in [-1., 1.] {
        let p = |x, y, z: f32| root + Vec3::new(x, y, side * z) * size;
        curve(
            &mut b,
            &[
                p(0.09, 0.51, 0.66),
                p(0.77, 0.75, 0.79),
                p(1.17, 0.06, 0.71),
                p(0.61, -0.38, 0.87),
                p(0., -0.4, 0.68),
            ],
            size * 0.16,
            size * 0.145,
        );
        if s == CatBones {
            taper(&mut b, p(1., 0., 0.46), p(1., -1., 0.47), 0.052, 0.006);
        }
    }
    match s {
        MammothBones => tusks(&mut b, Woolly, root + Vec3::X * 0.32),
        HornedBones => horns(&mut b, Aurochs, root + Vec3::Y * 0.18),
        BirdBones => {
            taper(&mut b, root, root + Vec3::new(0.91, -0.25, 0.), 0.24, 0.022);
            bird_bones(&mut b, &trunk, root);
        }
        _ => {}
    }
    vec![(painted(b, IVORY), Motion::Still)]
}

pub fn model(s: Species) -> Model {
    let model = match s {
        MammothBones | HornedBones | BirdBones | CatBones => remains(s),
        Kangaroo => kangaroo::model(),
        Megalania => lizards::model(lizards::Lizard::Megalania),
        Gastornis | TerrorBird | GroundSloth => upright(s),
        Smilodon | CaveLion | CaveBear | MarsupialLion => sleeper(s),
        s => match giants::model(s).or_else(|| great_birds::model(s)) {
            Some(model) => model,
            None if s.family() => elephant(s),
            None => beast(s),
        },
    };
    skinned(model, skin(s))
}

/// The skin under a species' coat colour.
fn skin(s: Species) -> coat::Skin {
    use coat::Skin::*;
    match s {
        // Bones, and the big birds' feathers.
        MammothBones | HornedBones | BirdBones | CatBones | Gastornis | TerrorBird => Smooth,
        // The cold-steppe giants and the bears, sloths and bison wore long, shaggy coats.
        SteppeMammoth | Woolly | Mastodon | CaveBear | GroundSloth | Bison => Shag,
        // The warm-climate elephants and the brontothere were thick-skinned and near hairless;
        // the glyptodont's skin shows only between its shell's plates.
        EarlyMammoth | StraightTusk | Columbian | Deinotherium | Stegodon | Megacerops
        | Glyptodont => Hide,
        Megalania => FineScales,
        Daeodon | Moropus | GiantDeer | Rhino | CaveLion | Diprotodon | Kangaroo | Smilodon
        | Aurochs | Buffalo | MarsupialLion => Fur,
        _ => giants::skin(s)
            .or_else(|| great_birds::skin(s))
            .expect("every animal has a skin"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::region::biome::BiomeClass::{self, *};
    use timefly_core::vegetation::continent::Continent::{self, *};
    /// The range rule takes a [`YearsBp`]; these tests give ages in years.
    fn choose(
        age: f64,
        c: Continent,
        lat: f64,
        lon: f64,
        b: BiomeClass,
        seed: u32,
    ) -> Option<Species> {
        timefly_core::fauna::cenozoic::choose(YearsBp(age), c, lat, lon, b, seed)
    }
    #[test]
    fn plains_bison_until_the_1870s_then_yellowstone() {
        let bison = |age, lat, lon| {
            (0..400).any(|s| choose(age, Americas, lat, lon, Steppe, s) == Some(Bison))
        };
        assert!(bison(500., 40., -100.));
        assert!(bison(10000., 40., -100.));
        assert!(!bison(97., 40., -100.));
        assert!(bison(0., 44.6, -110.5));
        assert!(!bison(21000., 40., -100.));
    }
    #[test]
    fn geographic_and_temporal_limits() {
        for lon in [-179., 179.5] {
            for age in [5000., 4500.] {
                assert_eq!(choose(age, Eurasia, 71.2, lon, Tundra, 100), Some(Woolly));
            }
            assert_eq!(choose(3000., Eurasia, 71.2, lon, Tundra, 100), None);
        }
        assert_eq!(choose(5000., Eurasia, 69., 170., Tundra, 100), None);
        assert_eq!(
            choose(50_000., Australia, -25., 135., Steppe, 120),
            Some(Diprotodon)
        );
        assert_eq!(choose(21_000., Australia, -25., 135., Steppe, 120), None);
        assert_eq!(
            choose(35e6, Americas, 44., -103., Steppe, 100),
            Some(Megacerops)
        );
        assert_eq!(
            choose(35e6, Africa, 20., 10., Steppe, 100),
            Some(Arsinoitherium)
        );
        // Nothing is known of Madagascar's or New Zealand's land animals of the time, and
        // Antarctica had none once its ice had come.
        assert_eq!(choose(35e6, Africa, -24., 42., Steppe, 100), None);
        assert_eq!(choose(35e6, Australia, -51., 172., Steppe, 100), None);
        assert_eq!(choose(20e6, Antarctica, -75., 60., Tundra, 100), None);
        assert_eq!(choose(21_000., Eurasia, 60., 80., IceCap, 100), None);
    }
    #[test]
    fn megalania_hunts_in_the_east_of_ice_age_australia() {
        let there = |age, lat, lon| {
            (0..9_000)
                .any(|s| choose(age, Australia, lat, lon, MonsoonSavanna, s) == Some(Megalania))
        };
        for (place, lat, lon) in [
            ("Darling Downs", -27.6, 151.5),
            ("Bluff Downs", -19.7, 145.5),
            ("Cuddie Springs", -30.4, 147.3),
            ("Lake Eyre", -28.4, 137.4),
            ("Naracoorte", -37., 140.8),
        ] {
            assert!(there(50_000., lat, lon), "{place}");
            assert!(!there(21_000., lat, lon), "{place}");
        }
        for (place, lat, lon) in [("Perth", -31.9, 116.), ("Tasmania", -42., 146.6)] {
            assert!(!there(50_000., lat, lon), "{place}");
        }
    }
    #[test]
    fn each_model_is_reachable_and_has_finite_geometry() {
        let mut seen = [false; ALL.len()];
        for age in timefly_core::deep_time::STANDARD_SNAPSHOTS {
            for (c, lat, lon) in [
                (Americas, 40., -98.),
                (Americas, -24., -52.),
                (Eurasia, 49., 12.),
                (Africa, -15., 24.),
                (Africa, -2., 35.),
                (Australia, -28., 144.),
                (Antarctica, -68., -60.),
                (Eurasia, 45., 105.),
                (Eurasia, 12., 105.),
                (Eurasia, 50., 60.),
                (Eurasia, 34., 88.),
                (Eurasia, 72., 100.),
                (Australia, -45., 170.),
                (Africa, -20., 46.),
            ] {
                for biome in [Steppe, TemperateBroadleaf, Tundra] {
                    for seed in 0..160 {
                        if let Some(s) = choose(age, c, lat, lon, biome, seed) {
                            seen[s as usize] = true;
                        }
                    }
                }
            }
        }
        for (i, &s) in ALL.iter().enumerate() {
            assert_eq!(i, s as usize);
            assert!(seen[i], "{s:?}");
            for (Painted(mesh, ..), _) in model(s) {
                let vertices = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(
                    !vertices.is_empty() && vertices.iter().flatten().all(|v| v.is_finite()),
                    "{s:?}"
                );
            }
        }
    }

    /// Whether `s` can turn up at a place.
    fn lives(s: Species, age: f64, c: Continent, lat: f64, lon: f64, b: BiomeClass) -> bool {
        (0..2_000).any(|seed| choose(age, c, lat, lon, b, seed) == Some(s))
    }

    #[test]
    fn every_land_with_fossils_has_its_giant_from_fifty_million_years_ago_on() {
        for (s, age, c, lat, lon) in [
            (Uintatherium, 50e6, Americas, 45., -95.),
            (Coryphodon, 50e6, Americas, 75., -70.),
            (Coryphodon, 50e6, Eurasia, 45., 105.),
            (Numidotherium, 50e6, Africa, 20., 5.),
            (Numidotherium, 50e6, Eurasia, 12., 40.),
            (Carodnia, 50e6, Americas, -25., -40.),
            (Notiolofos, 35e6, Antarctica, -65., -60.),
            (GiantRhino, 35e6, Eurasia, 43., 108.),
            (Embolotherium, 35e6, Eurasia, 43., 108.),
            (Palaeotherium, 35e6, Eurasia, 44., 2.),
            (Arsinoitherium, 35e6, Eurasia, 15., 45.),
            (Astrapothere, 20e6, Americas, -45., -65.),
            (Gomphotherium, 20e6, Eurasia, 45., 10.),
            (Gomphotherium, 10e6, Americas, 40., -100.),
            (Deinotherium, 20e6, Africa, 0., 33.),
            (Dromornis, 10e6, Australia, -30., 134.),
            (Moa, 5e6, Australia, -44., 171.),
            (ElephantBird, 20e6, Africa, -20., 45.),
        ] {
            assert!(lives(s, age, c, lat, lon, TemperateBroadleaf), "{s:?}");
        }
    }

    #[test]
    fn the_older_deserts_are_seldom_crossed_and_the_ice_ages_never() {
        let met = |age, lat, lon, b| {
            let seeds = 0..9_000;
            (seeds.filter(|&s| choose(age, Africa, lat, lon, b, s).is_some())).count()
        };
        let (desert, steppe) = (met(20e6, 20., 10., HotDesert), met(20e6, 20., 10., Steppe));
        assert!(desert > 0 && desert * 2 < steppe, "{desert} of {steppe}");
        assert_eq!(met(300_000., 20., 10., HotDesert), 0);
    }

    #[test]
    fn the_ice_ages_cold_lands_have_their_cattle_and_rhinoceros() {
        for age in [1e6, 300_000., 50_000., 2_000., 0.] {
            assert!(lives(Yak, age, Eurasia, 34., 88., Tundra), "{age}");
            assert!(lives(Muskox, age, Americas, 73., -110., Tundra), "{age}");
        }
        // Not down on the plains of the Ganges, nor in Siberia today.
        assert!(!lives(Yak, 0., Eurasia, 28.5, 78., Steppe));
        assert!(!lives(Muskox, 0., Eurasia, 73., 100., Tundra));
        for age in [1e6, 300_000., 50_000.] {
            assert!(
                lives(Elasmotherium, age, Eurasia, 50., 60., Steppe),
                "{age}"
            );
        }
        assert!(!lives(Elasmotherium, 21_000., Eurasia, 50., 60., Steppe));
        assert!(lives(
            StraightTusk,
            300_000.,
            Africa,
            0.,
            35.,
            MonsoonSavanna
        ));
        assert!(lives(Stegodon, 1e6, Eurasia, 14., 102., MonsoonSavanna));
    }

    #[test]
    fn the_great_birds_of_the_islands_outlast_the_ice_age_and_not_the_people() {
        assert!(lives(Moa, 1_000., Australia, -44., 171., Steppe));
        assert!(!lives(Moa, 500., Australia, -44., 171., Steppe));
        assert!(lives(ElephantBird, 2_000., Africa, -24., 45., Steppe));
        assert!(!lives(ElephantBird, 500., Africa, -24., 45., Steppe));
    }
}
