//! Three lots of sand that are going somewhere, slowly.
use super::*;

const RED: Colour = [204, 118, 66];
const RED_LEE: Colour = [168, 84, 52];
const PAN: Colour = [234, 222, 196];
const GOLD: Colour = [226, 178, 112];
const GOLD_LEE: Colour = [196, 142, 86];
const CORAL: Colour = [224, 146, 84];
const CORAL_LEE: Colour = [196, 116, 66];

/// How far `p` is outside the white pan of Deadvlei, which is a bit like a footprint. `+x` is the wide end.
fn outside(p: Vec2) -> f32 {
    let half = 150. + 62. * ease(-300., 260., p.x);
    let d = p - Vec2::new(p.x.clamp(-300., 260.), 0.);
    d.length() - half
}

/// Deadvlei. The river used to come here, and then the sand got in the way.
pub(super) fn deadvlei(s: &mut Site) {
    let phase = s.phase.unwrap_or("photos");
    let half = [760., 520.];
    // Big Daddy's at the far end. It's 300 m tall in real life, and so is this.
    let high = |p: Vec2| {
        let out = outside(p);
        let ring = ease(8., 150., out) * (62. + 24. * (0.011 * p.x + 0.7).sin());
        let big = 190.
            * (1. - p.distance(Vec2::new(570., 65.)) / 250.)
                .max(0.)
                .powf(1.1);
        ring.max(big * ease(0., 60., out))
    };
    sand(s, half, [88, 72], [RED, RED_LEE], high);
    let pan: Vec<Vec2> = (0..28)
        .map(|i| {
            let a = Vec2::from_angle(TAU * (i as f32 + 0.5) / 28.);
            let from = if a.x > 0. { 260. } else { -300. };
            let r = if a.x > 0. { 214. } else { 156. };
            Vec2::new(from, 0.) + r * a
        })
        .collect();
    s.polygon(PAN, &pan, 0., 1.4);
    let green = phase == "river";
    if green {
        for (x, z, l, w) in [
            (-160., 20., 120., 34.),
            (60., -50., 90., 40.),
            (250., 60., 80., 50.),
        ] {
            let pool: Vec<Vec2> = ring([l, w], f32::abs(x) as usize)
                .iter()
                .map(|p| *p + Vec2::new(x, z))
                .collect();
            s.polygon([112, 162, 172], &pool, 0.4, 1.8);
        }
    }
    for i in 0..s.steps(46, 26, 12) {
        let p = Vec2::new(-400. + 760. * odd(i), -130. + 260. * odd(i + 60));
        if outside(p) > -22. {
            continue;
        }
        thorn(s, p, 1.3, 9. + 6. * odd(i + 120), green, i);
    }
    match phase {
        "river" => folk(s, &[(-40., 60.), (-36., 62.), (-30., 58.)], 1.4),
        "photos" => {
            folk(
                s,
                &[
                    (-60., 20.),
                    (-52., 26.),
                    (10., -30.),
                    (30., 8.),
                    (130., 40.),
                    (136., 44.),
                ],
                1.4,
            );
            // They run down Big Daddy, which takes one minute. Up takes two hours.
            for i in 0..5 {
                let p = Vec2::new(500. - 11. * i as f32, 60. - 3. * i as f32);
                folk(s, &[(p.x, p.y)], high(p) + LOW - 1.);
            }
        }
        _ => {}
    }
}

/// A camel thorn, with leaves or, since about 1380, without.
fn thorn(s: &mut Site, p: Vec2, lo: f32, h: f32, green: bool, seed: usize) {
    let c = if green { OAK } else { [62, 50, 46] };
    let lean = 0.5 * Vec2::from_angle(TAU * odd(seed + 200));
    let fork = point(p + lean, lo + 0.42 * h);
    s.beam(c, point(p, lo - 0.3), fork, 0.036 * h);
    for k in 0..s.steps(5, 4, 3) {
        let v = Vec2::from_angle(TAU * (k as f32 / 5. + odd(seed + k)));
        let tip = fork + point(0.3 * h * v, h * (0.24 + 0.3 * odd(seed + 9 * k)));
        s.rod(c, fork, tip, 0.017 * h);
        if s.near() {
            let mid = 0.5 * (fork + tip);
            let twig = mid + point(0.12 * h * v.perp(), 0.14 * h);
            s.rod(c, mid, twig, 0.01 * h);
        }
    }
    if green {
        for k in 0..3 {
            let v = 0.2 * h * Vec2::from_angle(2.1 * k as f32 + seed as f32);
            let y = lo + h * (0.74 + 0.06 * k as f32);
            s.post(
                tone([112, 136, 74], 9 * k - 9),
                p + lean + v,
                &[
                    (0.1 * h, y - 0.05 * h),
                    (0.3 * h, y),
                    (0.2 * h, y + 0.1 * h),
                    (0., y + 0.14 * h),
                ],
                s.steps(10, 7, 5),
            );
        }
    }
}

/// 'Uruq Bani Ma'arid: long red dunes with a flat street of stones between them.
pub(super) fn uruq(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let half = [540., 380.];
    let high = |p: Vec2| {
        let wave = 16. * (0.012 * p.x).sin() + 7. * (0.031 * p.x + 1.).sin();
        let star = 0.86 + 0.14 * (0.0145 * p.x).cos();
        ridge(p, -170. + wave, 92. * star, 170., 1.)
            .max(ridge(p, 215. - 0.8 * wave, 70. * star, 130., -1.))
            .max(1.6 * (0.09 * p.x).sin() * ease(180., 260., p.y.abs()))
    };
    sand(s, half, [96, 72], [CORAL, CORAL_LEE], high);
    let street: Vec<Vec2> = ring([330., 44.], 4)
        .iter()
        .map(|p| *p + Vec2::Y * 36.)
        .collect();
    s.polygon([206, 188, 160], &street, 0.3, 1.5);
    for i in 0..s.steps(44, 24, 9) {
        let p = Vec2::new(-280. + 560. * odd(i), 8. + 58. * odd(i + 50));
        let c = tone([134, 142, 92], 10 * (i as i32 % 3) - 8);
        s.boulder(c, p, 1.3, 0.8 + 1.1 * odd(i + 90));
    }
    if phase != "empty" {
        let n = if phase == "back" { 11 } else { 17 };
        for i in 0..n {
            let p = Vec2::new(-34. + 68. * odd(i + 7), 20. + 32. * odd(i + 27));
            oryx(s, p, 0.5 * odd(i + 47) - 0.2, 1.5);
        }
    }
    match phase {
        "empty" => {
            // One pair of horns on the ground.
            for z in [-0.1, 0.1] {
                s.rod(
                    [62, 52, 48],
                    Vec3::new(2., 1.6, 36. + z),
                    Vec3::new(2.7, 1.7, 36. + 3. * z),
                    0.03,
                );
            }
        }
        "back" => {
            folk(s, &[(52., 44.), (54., 46.)], 1.5);
            s.block([206, 212, 204], [58., 46., 0.5, 0.5], 1.3, 2.6);
        }
        _ => {}
    }
}

/// The Singing Dune, which hums when anybody walks on it, and can't be made to stop halfway through.
pub(super) fn singing(s: &mut Site) {
    let phase = s.phase.unwrap_or("slide");
    let half = [700., 330.];
    let high = |p: Vec2| {
        let bend = 34. * (0.0062 * p.x).sin();
        let ends = 1. - ease(300., 640., p.x.abs());
        let h = 126. - 24. * (0.0083 * p.x).sin().powi(2);
        ridge(p, bend, h * ends, 230., 1.)
    };
    sand(s, half, [96, 72], [GOLD, GOLD_LEE], high);
    for i in 0..s.steps(70, 34, 12) {
        let a = Vec2::from_angle(TAU * odd(i));
        let p = a * Vec2::new(620., 292.) * (0.94 + 0.05 * odd(i + 80));
        s.boulder([146, 142, 98], p, 0.2, 1. + 1.3 * odd(i + 160));
    }
    match phase {
        "riders" => {
            for i in 0..4 {
                let p = Vec2::new(-20. + 7. * i as f32, 246. + 2. * odd(i));
                horse(s, p, 0.1, high(p) + LOW);
            }
        }
        "slide" => {
            for i in 0..7 {
                let p = Vec2::new(4. * i as f32 - 12., 34. + 15. * i as f32 * odd(i + 3));
                folk(s, &[(p.x, p.y)], high(p) + LOW - 0.6);
            }
            folk(s, &[(-6., 250.), (-3., 252.), (2., 251.)], LOW + 0.3);
        }
        _ => {}
    }
}

fn horse(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [122, 82, 58];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.7, 0.6], lo + 0.8, lo + 1.45);
        for (x, z) in [(-0.7, -0.2), (0.7, -0.2), (0.7, 0.2), (-0.7, 0.2)] {
            s.block(c, [x, z, 0.16, 0.16], lo - 0.3, lo + 0.9);
        }
        s.beam(
            c,
            Vec3::new(0.7, lo + 1.3, 0.),
            Vec3::new(1.2, lo + 2., 0.),
            0.18,
        );
        s.block(c, [1.4, 0., 0.6, 0.24], lo + 1.85, lo + 2.15);
        s.seated([176, 66, 56], Vec2::ZERO, Vec2::X, lo + 1.4, 1.1);
    });
}
