//! St Barbara's at Kutná Hora: the miners' own church, with three tents for a roof. `+x` is east. The tower
//! end stayed a bare wall from 1558 until 1905.
use super::*;

const STONE: Colour = [196, 182, 150];
const PALE: Colour = [216, 204, 174];
const ROOF: Colour = [92, 98, 112];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let west = match phase {
        "choir" => 8.,
        "now" => -32.,
        _ => -25.,
    };
    s.block(FLAGS, [-36., 0., 12., 40.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        choir(s);
        nave(s, west, phase);
        if phase == "now" {
            front(s);
        } else {
            s.block(PALE, [west - 0.3, 0., 1.2, 25.], 0., 26.);
        }
    });
    roofs(s, west, phase);
}

fn window(s: &mut Site, p: Vec2, out: Vec2, y: f32, [w, h]: [f32; 2]) {
    let at = point(p, y);
    s.light(PALE, at, out, [w + 0.8, h + 0.7], true);
    s.light(PANE, at + point(out * 0.07, 0.35), out, [w, h], true);
    if s.near() {
        for u in [-0.25, 0.25] {
            let q = at + point(out * 0.12 + out.perp() * u * w, 0.35);
            s.beam(PALE, q, q + Vec3::Y * h * 0.7, 0.1);
        }
    }
}

fn spike(s: &mut Site, p: Vec2, [half, lo, hi]: [f32; 3]) {
    s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 0., lo);
    s.taper(PALE, [p.x, p.y, 2.3 * half, 2.3 * half], lo, hi, [0.1, 0.1]);
    if s.near() {
        for k in [0.3, 0.6] {
            s.boulder(PALE, p, lo + k * (hi - lo), 0.9 * half * (1. - k) + 0.3);
        }
    }
}

/// The east end: a tall middle with a ring of low chapels, and a double row of leaning arches over them.
fn choir(s: &mut Site) {
    let o = Vec2::new(12., 0.);
    let around = |r: f32, k: f32| -> Vec<Vec2> {
        (0..=8)
            .map(|i| {
                let a = PI * (i as f32 / 8. - 0.5);
                o + Vec2::new(r * a.cos() * k, r * a.sin())
            })
            .collect()
    };
    s.polygon(STONE, &around(23.6, 1.), 0., 11.);
    s.polygon(PALE, &around(24., 1.), 10.4, 11.4);
    s.polygon(STONE, &around(11.6, 1.15), 0., 26.);
    s.polygon(PALE, &around(12., 1.15), 25.2, 26.4);
    for i in 0..8 {
        let a = PI * ((i as f32 + 0.5) / 8. - 0.5);
        let v = Vec2::from_angle(a);
        let r = 23.6 * (PI / 16.).cos() + 0.04;
        window(s, o + v * r, v, 2.4, [4., 6.6]);
        let q = Vec2::new(v.x * 13.2, v.y * 11.6) * 0.99;
        window(s, o + q, v, 13.4, [2.8, 9.]);
    }
    for i in 0..=8 {
        let v = Vec2::from_angle(PI * (i as f32 / 8. - 0.5));
        let p = o + v * 24.2;
        spike(s, p, [0.9, 15., 22.]);
        spike(s, o + v * 17.6, [0.7, 20., 26.]);
        for [a, b] in [
            [(24., 12.), (17.8, 18.)],
            [(17.4, 18.), (12.6, 24.)],
            [(17.4, 13.6), (12.6, 17.)],
        ] {
            s.beam(PALE, point(o + v * a.0, a.1), point(o + v * b.0, b.1), 0.4);
        }
    }
}

fn nave(s: &mut Site, west: f32, phase: &str) {
    let long = 13. - west;
    let mid = 0.5 * (13. + west);
    if phase == "choir" {
        s.block(STONE, [mid, 0., long, 24.], 0., 11.);
        return;
    }
    s.block(STONE, [mid, 0., long, 43.], 0., 12.);
    s.block(PALE, [mid, 0., long, 44.], 11.4, 12.4);
    s.block(STONE, [mid, 0., long, 25.], 0., 26.);
    s.block(PALE, [mid, 0., long, 26.], 25.2, 26.4);
    let n = (long / 7.4).round() as usize;
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for u in bays(long, n) {
            let x = mid + u;
            window(s, Vec2::new(x, side * 21.54), out, 2.6, [4.2, 7.]);
            window(s, Vec2::new(x, side * 12.54), out, 14., [4.4, 9.4]);
            let q = x + 0.5 * long / n as f32;
            spike(s, Vec2::new(q, side * 22.6), [1., 16., 23.]);
            let [a, b] = [
                Vec3::new(q, 14.6, side * 22.2),
                Vec3::new(q, 23.4, side * 12.6),
            ];
            s.beam(PALE, a, b, 0.45);
            s.beam(PALE, a - Vec3::Y * 3., b - Vec3::Y * 6., 0.35);
        }
    }
}

/// Three tents in a row; a plain long roof took their place for a while.
fn roofs(s: &mut Site, west: f32, phase: &str) {
    let long = 25. - west;
    if phase == "saddle" {
        let plan = [0.5 * (25. + west), 0., long, 26.];
        s.ridged(TILES, plan, 26.4, 14.);
        s.post(
            COPPER,
            Vec2::new(4., 0.),
            &[(1.4, 38.), (1.4, 42.), (0.1, 48.)],
            8,
        );
        return;
    }
    let tents: &[(f32, f32, f32)] = match phase {
        "choir" => &[(16., 18., 46.)],
        "now" => &[(16., 19., 47.), (-3., 19., 50.), (-22.4, 19.6, 47.)],
        _ => &[(16., 18., 47.), (-1., 17., 50.), (-17., 16., 47.)],
    };
    for &(x, l, top) in tents {
        // The sides sag inwards, as cloth does.
        s.taper(ROOF, [x, 0., l, 26.], 26.4, 34., [0.56 * l, 13.]);
        s.taper(ROOF, [x, 0., 0.56 * l, 13.], 34., top, [0.3, 0.3]);
        s.post(
            GOLD,
            Vec2::new(x, 0.),
            &[(0.16, top - 0.6), (0.4, top + 0.5), (0.05, top + 3.)],
            6,
        );
    }
}

/// The west front of 1905, with a pointed gable, a rose of glass and two stair turrets.
fn front(s: &mut Site) {
    let x = -32.4;
    s.block(STONE, [x, 0., 2., 27.], 0., 26.);
    let line = [Vec2::new(-8., 0.), Vec2::new(8., 0.), Vec2::new(0., 9.)];
    s.relief(PALE, Vec3::new(x - 0.8, 26., 0.), Vec2::NEG_X, &line, 0.8);
    let v = Vec2::NEG_X;
    window(s, Vec2::new(x - 1.04, 0.), v, 11., [7., 11.]);
    for (z, w, h) in [(0., 5., 7.6), (-16., 3., 5.), (16., 3., 5.)] {
        let at = Vec3::new(if z == 0. { x - 1.1 } else { -32.1 }, LOW, z);
        s.light(PALE, at, v, [w, h], true);
        s.light(OAK, at - Vec3::X * 0.08, v, [w - 1.6, h - 1.8], true);
    }
    for z in [-12., 12.] {
        let p = Vec2::new(x, z);
        s.post(STONE, p, &[(2., 0.), (2., 28.)], 8);
        s.steep(PALE, p, [2.3, 28., 38.], 8);
    }
}
