//! Engelsberg, an ironworks in a wood. The furnace needed iron from the ground, charcoal from the trees and
//! water to blow the bellows, and somebody awake all night. `+x` runs along the furnace house.
use super::*;

const SLAG: Colour = [112, 122, 128];
const TIMBERS: Colour = [134, 96, 70];
const WATER: Colour = [92, 126, 142];

pub(super) fn works(s: &mut Site) {
    let phase = s.phase;
    stream(s);
    match phase {
        Some("hut") => hut(s),
        _ => furnace(s, phase == Some("busy")),
    }
    if phase != Some("hut") {
        manor(s);
        towers(s);
    }
    for (i, (x, z)) in [
        (-52., -30.),
        (-44., -44.),
        (-20., -40.),
        (48., -38.),
        (56., -20.),
        (-58., 20.),
        (60., 34.),
        (-30., 70.),
        (34., 72.),
    ]
    .into_iter()
    .enumerate()
    {
        if i % 3 == 2 {
            tree(s, Vec2::new(x, z), 13., i);
        } else {
            pine(s, Vec2::new(x, z), 17. + (i % 4) as f32, i);
        }
    }
}

/// The water that did the work, in a ditch past the furnace house and over a small dam.
fn stream(s: &mut Site) {
    s.block(WATER, [0., -17., 116., 5.], 0., 0.64);
    for z in [-20., -14.] {
        s.block(STONE, [0., z, 116., 1.], 0., 0.95);
    }
    s.block(LOG, [26., -17., 1.2, 7.], 0., 2.2);
}

fn wheel(s: &mut Site, p: Vec2, y: f32, r: f32) {
    let at =
        |a: f32, k: f32, z: f32| Vec3::new(p.x + k * r * a.cos(), y + k * r * a.sin(), p.y + z);
    let n = s.steps(16, 10, 8);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| 2. * PI * i as f32 / n as f32);
        for z in [-0.7, 0.7] {
            s.rod(OAK, at(a, 1., z), at(b, 1., z), 0.14);
        }
        s.rod(OAK, at(a, 1., -0.7), at(a, 1., 0.7), 0.16);
        if i % 2 == 0 {
            s.rod(OAK, at(a, 0., 0.), at(a, 1., 0.), 0.1);
        }
    }
    s.rod(OAK, at(0., 0., -1.2), at(0., 0., 3.), 0.3);
}

/// The first one: a square pile of stone and logs with a fire in it.
fn hut(s: &mut Site) {
    s.taper(STONE, [4., -6., 9., 9.], 0., 6.6, [7., 7.]);
    s.block(LOG, [4., -6., 8., 8.], 6.4, 8.);
    s.post(
        [226, 128, 54],
        Vec2::new(4., -6.),
        &[(1.4, 7.6), (0.8, 8.8), (0., 9.8)],
        6,
    );
    s.light(DARK, Vec3::new(4., 0.6, -1.35), Vec2::Y, [2.6, 2.6], false);
    s.gabled(TIMBERS, [16., -6., 13., 8.], [3.6, 6.8]);
    s.block(TIMBERS, [16., -6., 13., 8.], 0., 3.6);
    s.ridged(SHAKES, [16., -6., 14., 9.], 3.6, 3.5);
    wheel(s, Vec2::new(15., -12.4), 2.4, 2.6);
    s.block(TIMBERS, [-20., 8., 14., 7.], 0., 3.);
    s.ridged(GRASS, [-20., 8., 15., 8.2], 3., 2.6);
    heaps(s, 5);
    folk(s, &[(3., 2.), (6., 3.), (-10., 4.), (24., 6.)], 0.62);
}

/// Heaps of ore and charcoal.
fn heaps(s: &mut Site, n: usize) {
    for i in 0..n {
        let c = if i % 2 == 0 { DARK } else { [122, 88, 74] };
        let p = Vec2::new(-6. + 5.6 * i as f32, 14. + 3. * (i % 2) as f32);
        s.post(c, p, &[(2.6, 0.), (1.4, 1.5), (0., 2.2)], s.steps(9, 7, 5));
    }
}

/// The furnace house: timber, with the chimney of the furnace coming up through it.
fn furnace(s: &mut Site, busy: bool) {
    let c = [0., -3., 34., 14.];
    s.block(SLAG, [0., -3., 34.6, 14.6], 0., 2.6);
    s.block(TIMBERS, c, 2.5, 8.);
    s.gabled(TIMBERS, c, [7.9, 13.4]);
    s.ridged(SHAKES, [0., -3., 35.4, 15.6], 8., 5.8);
    glaze(s, Some(WHITE), c, &[4.2], [1.2, 1.8, 5.6]);
    // The stack, with a wooden crown round its mouth.
    s.taper(SLAG, [5., -3., 8.4, 8.4], 2., 15.6, [6.4, 6.4]);
    s.block(TIMBERS, [5., -3., 8.6, 8.6], 15.4, 18.6);
    s.hipped(SHAKES, [5., -3., 9.6, 9.6], [18.6, 21.4]);
    if busy {
        s.post(
            [228, 132, 58],
            Vec2::new(5., -3.),
            &[(1., 21.), (0.6, 22.4), (0., 23.8)],
            6,
        );
        s.light(
            [232, 140, 64],
            Vec3::new(5., 0.8, 4.36),
            Vec2::Y,
            [2.8, 3.],
            false,
        );
    } else {
        s.light(DARK, Vec3::new(5., 0.8, 4.36), Vec2::Y, [2.8, 3.], false);
    }
    // The way up for the ore, so that it went in at the top.
    s.block(TIMBERS, [-25., -3., 17., 3.4], 5.6, 6.);
    for x in [-32., -26., -20.] {
        for z in [-4.3, -1.7] {
            s.block(OAK, [x, z, 0.4, 0.4], 0., 5.7);
        }
    }
    s.block(TIMBERS, [-38., -3., 12., 10.], 0., 6.);
    s.ridged(SHAKES, [-38., -3., 13., 11.4], 6., 4.);
    // The hammer's own house, over the stream.
    s.block(FALU, [36., -7., 16., 10.], 0., 4.4);
    s.ridged(SHAKES, [36., -7., 17., 11.4], 4.4, 4.);
    wheel(s, Vec2::new(12., -12.6), 2.6, 2.9);
    wheel(s, Vec2::new(36., -14.2), 2.6, 2.7);
    if busy {
        heaps(s, 7);
        // A sledge of charcoal, with a horse who'd rather not.
        s.block(OAK, [-22., 13., 4., 1.8], 0.7, 2.2);
        s.block(DARK, [-22., 13., 3.6, 1.5], 2.1, 2.8);
        s.block([124, 86, 60], [-17.6, 13., 2.2, 0.8], 1.6, 2.6);
        s.beam(
            [124, 86, 60],
            Vec3::new(-16.6, 2.4, 13.),
            Vec3::new(-15.8, 3.4, 13.),
            0.5,
        );
        for x in [-18.4, -16.8] {
            for z in [12.75, 13.25] {
                s.block([124, 86, 60], [x, z, 0.24, 0.24], 0.5, 1.7);
            }
        }
        folk(
            s,
            &[(4., 9.), (6., 8.4), (-14., 11.), (22., 9.), (0., 40.)],
            0.62,
        );
    } else {
        folk(
            s,
            &[(4., 14.), (5.4, 15.), (3., 15.4), (6.4, 13.6), (-8., 40.)],
            0.62,
        );
    }
}

/// Two round towers built out of slag, which is what's left when the iron has gone.
fn towers(s: &mut Site) {
    for x in [-26., 26.] {
        let p = Vec2::new(x, 34.);
        let n = s.steps(16, 10, 7);
        s.post(SLAG, p, &[(3.2, 0.), (3., 6.4)], n);
        s.post(
            SHAKES,
            p,
            &[(3.8, 6.3), (2.6, 8.4), (0.4, 10.4), (0., 11.6)],
            n,
        );
        s.light(DARK, Vec3::new(x, 0.6, 37.1), Vec2::Y, [1.2, 2.2], false);
    }
}

/// The owner's house, yellow with a bent roof, and its two wings.
fn manor(s: &mut Site) {
    let ochre = [226, 190, 118];
    for (x, l, w, h, r) in [
        (0., 22., 11., 6.6, 12.4),
        (-22., 8., 14., 3.8, 7.6),
        (22., 8., 14., 3.8, 7.6),
    ] {
        let c = [x, 52., l, w];
        s.block(STONE, [x, 52., l + 0.4, w + 0.4], 0., 0.9);
        s.block(ochre, c, 0.8, h);
        s.block(WHITE, [x, 52., l + 0.7, w + 0.7], h - 0.3, h + 0.1);
        let mid = h + 0.55 * (r - h);
        s.taper(
            DARK,
            [x, 52., l + 0.9, w + 0.9],
            h + 0.1,
            mid,
            [l - 2.4, w - 2.4],
        );
        s.hipped(DARK, [x, 52., l - 1.8, w - 1.8], [mid, r]);
        let feet: &[f32] = if h > 5. { &[1.4, 4.2] } else { &[1.4] };
        glaze(s, Some(WHITE), c, feet, [1.1, 1.7, 3.]);
        chimney(s, STONE, Vec2::new(x - 0.2 * l, 52.), [mid, r + 1.6]);
        s.square_pane(
            OAK,
            Vec3::new(x, 0.9, 52. - 0.5 * w - 0.05),
            Vec2::NEG_Y,
            [1.6, 2.5],
        );
    }
    s.block([206, 190, 158], [0., 39., 8., 14.], 0., 0.63);
}
