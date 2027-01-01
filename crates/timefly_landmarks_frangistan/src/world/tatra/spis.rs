//! Spiš Castle on its white rock: one huge round keep in the 12th century, then palaces, then two more yards,
//! each bigger than the last, until it covered four hectares. It burned in 1780. `+x` is east, `+z` south.
use super::*;

const STONE: Colour = [206, 196, 172];
const PALE: Colour = [224, 214, 190];
const ROCK: Colour = [186, 178, 156];
const TURF: Colour = [116, 140, 78];
/// Where the plan's own zero lies in the model.
const ZERO: Vec2 = Vec2::new(75., 5.);
/// The top of the rock, over the lowest yard, and the ground of the middle yard.
const TOP: f32 = 26.;
const MIDDLE: f32 = 9.;

const LOWER: [[f32; 2]; 16] = [
    [18., 7.],
    [-8., 13.],
    [-14., 33.],
    [-40., 56.],
    [-116., 161.],
    [-169., 188.],
    [-183., 177.],
    [-169., 139.],
    [-172., 113.],
    [-193., 95.],
    [-175., 78.],
    [-168., 40.],
    [-120., 21.],
    [-93., -29.],
    [-82., -77.],
    [-66., -83.],
];
const MID: [[f32; 2]; 14] = [
    [18., 7.],
    [28., 13.],
    [43., -3.],
    [25., -31.],
    [27., -79.],
    [37., -110.],
    [30., -120.],
    [-10., -120.],
    [-35., -124.],
    [-44., -136.],
    [-66., -83.],
    [-52., -45.],
    [-38., -14.],
    [-11., 11.],
];
const UPPER: [[f32; 2]; 14] = [
    [27., -84.],
    [34., -110.],
    [25., -136.],
    [36., -146.],
    [37., -157.],
    [15., -181.],
    [11., -196.],
    [-5., -197.],
    [-23., -189.],
    [-18., -157.],
    [-25., -140.],
    [-22., -120.],
    [-11., -106.],
    [8., -87.],
];

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase.unwrap_or("ruin");
    let [lower, mid, upper] = [&LOWER[..], &MID, &UPPER].map(|l| {
        let line: Vec<_> = l.iter().map(|p| Vec2::from(*p) + ZERO).collect();
        line
    });
    s.block(TURF, [0., 0., 246., 392.], 0., LOW);
    rock(s, &mid, &upper);
    let ruin = phase == "ruin";
    s.with_finish(Finish::Stone, |s| {
        if phase == "keep" {
            // 22.5 m across with walls 4 m thick. The rock moved under it and it fell.
            let p = Vec2::new(8., -118.) + ZERO;
            s.post(STONE, p, &[(11.4, TOP - 3.), (11.2, TOP + 20.)], 20);
            s.post(DARK, p, &[(7.4, TOP + 20.05), (7.3, TOP + 20.1)], 16);
            crown(s, p, 10.6, TOP + 20.);
            return;
        }
        keep(s, ruin);
        palace(s, ruin);
        ringed(s, STONE, &upper, [TOP - 3., TOP + 8.], 1.8, !ruin);
        if phase == "palace" {
            return;
        }
        wing(s, ruin);
        chapel(s, ruin);
        let open: Vec<_> = mid[..6].iter().chain(&mid[9..]).copied().collect();
        curtain(s, &open, [0., MIDDLE + 7.5], !ruin);
        curtain(s, &lower, [0., 7.], !ruin);
        gates(s, ruin);
        if !ruin {
            huts(s);
        }
    });
}

/// A wall along an open line.
fn curtain(s: &mut Site, line: &[Vec2], y: [f32; 2], teeth: bool) {
    for pair in line.windows(2) {
        s.strip(STONE, [pair[0], pair[1]], y, 1.6);
        if teeth {
            s.merlons(STONE, [pair[0], pair[1]], y[1], 2.6, [1.3, 1.1, 0.6]);
        }
        if s.near() {
            let way = pair[1] - pair[0];
            let n = (way.length() / 9.) as usize;
            for i in 0..n {
                let p = pair[0] + way * (i as f32 + 0.5) / n as f32;
                for out in [way.perp().normalize(), -way.perp().normalize()] {
                    s.square_pane(DARK, point(p + out * 0.82, y[1] - 2.4), out, [0.3, 1.2]);
                }
            }
        }
    }
}

fn crown(s: &mut Site, p: Vec2, r: f32, y: f32) {
    if !s.near() {
        return;
    }
    let n = (r * 2.6) as usize;
    for i in 0..n {
        let q = p + r * Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32);
        s.block(STONE, [q.x, q.y, 1.1, 1.1], y - 0.1, y + 1.3);
    }
}

/// The middle yard is a grassy step, and the upper castle stands on a crag of travertine.
fn rock(s: &mut Site, mid: &[Vec2], upper: &[Vec2]) {
    let about = |line: &[Vec2], at: Vec2, k: f32| -> Vec<Vec2> {
        line.iter().map(|p| (*p - at) * k).collect()
    };
    let at = Vec2::new(-14., -60.) + ZERO;
    s.placed(at, 0., |s| {
        let rings = [(about(mid, at, 1.05), 0.), (about(mid, at, 0.97), MIDDLE)];
        s.crag(&[ROCK, TURF], &rings, 14., 0.01);
    });
    let at = Vec2::new(6., -142.) + ZERO;
    s.placed(at, 0., |s| {
        let rings = [
            (about(upper, at, 1.42), 0.),
            (about(upper, at, 1.2), 12.),
            (about(upper, at, 1.04), TOP),
        ];
        s.crag(&[TURF, ROCK, TURF], &rings, 10., 0.02);
    });
}

fn keep(s: &mut Site, ruin: bool) {
    let p = Vec2::new(3., -128.) + ZERO;
    let hi = if ruin { TOP + 21. } else { TOP + 23. };
    s.post(PALE, p, &[(6., TOP - 3.), (5.8, hi)], 14);
    s.light(
        DARK,
        point(p + Vec2::X * 5.8, TOP + 8.),
        Vec2::X,
        [1.2, 2.2],
        false,
    );
    if ruin {
        // People climb it now, and there's a rail to hold on to.
        s.post(DARK, p, &[(4.9, hi + 0.05), (4.8, hi + 0.1)], 12);
        return;
    }
    crown(s, p, 5.4, hi);
    s.steep(SHINGLE, p, [5., hi, hi + 7.], 12);
}

/// The palace of the 13th century, with pairs of round-headed windows.
fn palace(s: &mut Site, ruin: bool) {
    let p = Vec2::new(-10., -181.) + ZERO;
    s.placed(p, 0.55, |s| {
        shell(s, [0., 0., 20., 15.], [TOP - 3., TOP + 13.], ruin);
        for v in SIDES {
            let far = if v.x == 0. { 7.5 } else { 10. };
            for u in [-5., 0., 5.] {
                for y in [2., 7.] {
                    let at = point(v * (far + 0.05) + v.perp() * u, TOP + y);
                    s.light(PALE, at, v, [2.6, 2.7], false);
                    for k in [-0.55, 0.55] {
                        let gap = point(v * 0.06 + v.perp() * k, 0.2);
                        s.light(DARK, at + gap, v, [0.8, 2.2], false);
                    }
                }
            }
        }
    });
}

/// Four walls round nothing, or a house with its roof on.
fn shell(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2], ruin: bool) {
    if !ruin {
        s.block(STONE, [x, z, l, w], lo, hi);
        saddle(
            s,
            SHINGLE,
            [x, z, l + 1., w + 1.],
            [hi, hi + 0.55 * w.min(l)],
        );
        return;
    }
    let o = Vec2::new(x, z);
    for (i, v) in SIDES.into_iter().enumerate() {
        let [far, long] = if v.x == 0. { [w, l] } else { [l, w] };
        let mid = o + v * 0.5 * (far - 1.3);
        let end = v.perp() * 0.5 * long;
        // The tops have crumbled, more at one end than the other.
        for k in 0..4 {
            let at = |t: f32| mid - end + 2. * end * t;
            let drop = 2.2 * ((2.3 * (4 * i + k) as f32).sin() + 1.);
            let part = [at(0.25 * k as f32), at(0.25 * (k + 1) as f32)];
            s.strip(STONE, part, [lo, hi - drop], 1.3);
        }
    }
}

/// The long house of the 15th and 16th centuries, bent along the west edge.
fn wing(s: &mut Site, ruin: bool) {
    for (x, z, l, w, yaw) in [
        (-16., -143., 26., 11., 1.36),
        (-9., -116., 30., 11., 0.75),
        (6., -100., 16., 9., 1.0),
        (26., -122., 24., 9., 1.9),
        (27., -160., 22., 9., 2.3),
    ] {
        s.placed(Vec2::new(x, z) + ZERO, yaw, |s| {
            shell(s, [0., 0., l, w], [TOP - 2., TOP + 10.], ruin);
            for side in [-1., 1.] {
                for u in bays(l - 2., (l / 5.) as usize) {
                    for y in [2., 6.4] {
                        let at = Vec3::new(u, TOP + y, side * (0.5 * w + 0.05));
                        s.square_pane(DARK, at, Vec2::new(0., side), [1.2, 1.8]);
                    }
                }
            }
        });
    }
}

fn chapel(s: &mut Site, ruin: bool) {
    s.placed(Vec2::new(-3., -155.) + ZERO, -0.3, |s| {
        shell(s, [0., 0., 14., 7.6], [TOP - 2., TOP + 11.], ruin);
        for u in [-3.4, 0.6, 4.6] {
            let at = Vec3::new(u, TOP + 3., 3.86);
            s.light(DARK, at, Vec2::Y, [1.3, 6.], true);
        }
        if !ruin {
            s.steep(SHINGLE, Vec2::new(-1., 0.), [0.9, TOP + 14., TOP + 21.], 8);
        }
    });
}

/// Square and round towers stand where the walls turn, and each yard has a gate of its own.
fn gates(s: &mut Site, ruin: bool) {
    for (x, z, w, high) in [
        (-177., 108., 10., 11.),
        (15., 1., 9., 13.),
        (-137., 167., 11., 13.),
        (-163., 46., 9., 11.),
    ] {
        let p = Vec2::new(x, z) + ZERO;
        s.block(STONE, [p.x, p.y, w, w], 0., high);
        for v in SIDES {
            s.light(
                DARK,
                point(p + v * (0.5 * w + 0.05), LOW),
                v,
                [3., 4.4],
                false,
            );
        }
        if !ruin {
            s.taper(
                SHINGLE,
                [p.x, p.y, w + 1., w + 1.],
                high,
                high + 6.,
                [0.3, 0.3],
            );
        }
    }
    let p = Vec2::new(-46., 8.) + ZERO;
    s.post(STONE, p, &[(5., 0.), (4.8, 9.)], 12);
    if !ruin {
        s.steep(SHINGLE, p, [5.4, 9., 15.], 12);
    }
}

fn huts(s: &mut Site) {
    for i in 0..9 {
        let t = i as f32 / 8.;
        let p = Vec2::new(-150., 128.).lerp(Vec2::new(-70., -26.), t) + ZERO;
        let long = 9. + 3. * (i % 3) as f32;
        s.placed(p, 2.05 + 0.2 * (i % 2) as f32, |s| {
            s.block(PALE, [0., 0., long, 6.], 0., 4.);
            saddle(s, SHINGLE, [0., 0., long + 1., 7.4], [3.8, 8.]);
        });
    }
}
