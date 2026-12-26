//! The Gothic cathedrals of France.
use super::fronts::{corners, cross, portal, shut, spire, tone};
use super::*;

const LIME: Colour = [206, 196, 170];

pub(super) fn chartres(s: &mut Site) {
    let look = Look {
        stone: LIME,
        inside: [222, 214, 194],
        roof: if s.phase == Some("copper") {
            COPPER
        } else {
            LEAD
        },
        pane: [62, 72, 96],
        glass: [[34, 62, 168], [148, 38, 52]],
        pointed: true,
        pictures: true,
    };
    let c = Church {
        look,
        west: -54.,
        bay: 6.6,
        bays: 7,
        cross: 14.,
        arm: 32.,
        wing: 7.5,
        choir: 4,
        nave: 8.2,
        side: 17.,
        chevet: 23.,
        arcade: 14.,
        aisle: 16.,
        sill: 20.5,
        wall: 37.,
        vault: 36.2,
        ridge: 51.,
        facets: 7,
        chapel: 4.6,
        flying: 2,
        gallery: true,
        outer: None,
    };
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
    });
    s.with_finish(Finish::Stone, |s| {
        let x = c.west - 5.;
        for z in [-5.1, 5.1] {
            shut(s, look, Vec2::new(x - 5., z), [2.4, 7.]);
        }
        portal(s, look, Vec2::new(x - 5., 0.), [3.4, 8.6], [16., 12., 10.]);
        s.block(look.stone, [x, 0., 10., 16.], 12., 45.);
        for (z, r) in [(0., 1.6), (-4.6, 1.3), (4.6, 1.3)] {
            s.light(
                look.pane,
                Vec3::new(x - 5., 14.6, z),
                Vec2::NEG_X,
                [2. * r, 9.8],
                true,
            );
        }
        s.round_window(
            look.stone,
            [look.pane; 2],
            Vec3::new(x - 5., 32.5, 0.),
            Vec2::NEG_X,
            6.,
        );
        s.round_window(
            look.stone,
            look.glass,
            Vec3::new(c.west + 0.05, 30., 0.),
            Vec2::X,
            6.,
        );
        s.roof_end(look.stone, x - 4., 8., [45., 51.6], 1.4);
        towers(s, look, x);
    });
}

fn towers(s: &mut Site, look: Look, x: f32) {
    for (side, half) in [(-1., 8.), (1., 8.)] {
        let p = Vec2::new(x, side * 15.6);
        s.block(look.stone, [p.x, p.y, 2. * half, 2. * half], 0., 44.);
        corners(s, look.stone, p, half, 2.4, [0., 44., 47.]);
        for lo in [6., 18., 31.] {
            s.louvres(p, half, [2., 2.6, lo, 9.], true);
        }
    }
    let south = Vec2::new(x, 15.6);
    s.post(look.stone, south, &[(8., 44.), (7.4, 58.)], 8);
    spire(s, look.stone, south, [7.4, 58., 103.]);
    let north = Vec2::new(x, -15.6);
    if s.phase == Some("early") {
        s.block(look.stone, [north.x, north.y, 14., 14.], 44., 58.);
        s.louvres(north, 7., [2., 3., 46., 9.], true);
        s.steep(LEAD, north, [8.6, 58., 88.], 4);
        cross(s, north, 88., 3.);
        return;
    }
    let pale = tone(look.stone, 8);
    s.block(pale, [north.x, north.y, 14., 14.], 44., 62.);
    s.louvres(north, 7., [2., 3.6, 46., 13.], true);
    corners(s, pale, north, 7., 1.8, [44., 64., 74.]);
    s.post(pale, north, &[(5.8, 62.), (5., 78.)], 8);
    spire(s, pale, north, [4.8, 78., 111.]);
}

/// The windows of these churches: dark blue-grey from outside, blue and red from inside.
const GLASS: [Colour; 2] = [[34, 62, 168], [148, 38, 52]];
const PANE: Colour = [62, 72, 96];

/// A tower `half` wide on each side over `p`, from the ground to `top`, with rows of openings that
/// start at `rows` and are `high`.
fn shaft(s: &mut Site, look: Look, p: Vec2, half: [f32; 2], [top, high]: [f32; 2], rows: &[f32]) {
    let stone = look.stone;
    s.block(stone, [p.x, p.y, 2. * half[0], 2. * half[1]], 0., top);
    for (i, k) in [-1., 1.]
        .into_iter()
        .flat_map(|i| [-1., 1.].map(|k| (i, k)))
    {
        let q = p + Vec2::new(i * half[0], k * half[1]);
        s.block(stone, [q.x, q.y, 2.2, 2.2], 0., top + 0.4);
    }
    for &lo in rows {
        for (out, near, wide) in [
            (Vec2::X, half[0], half[1]),
            (Vec2::NEG_X, half[0], half[1]),
            (Vec2::Y, half[1], half[0]),
            (Vec2::NEG_Y, half[1], half[0]),
        ] {
            let n = if wide > 4. { 2 } else { 1 };
            for i in 0..n {
                let u = wide * 0.84 * (2. * (i as f32 + 0.5) / n as f32 - 1.);
                let at = p + out * near + out.perp() * u;
                s.light(DARK, point(at, lo), out, [0.5 * wide.min(6.), high], true);
            }
        }
    }
}

/// A row of small statues in niches across a front at `x`, over `width`.
fn kings(s: &mut Site, c: Colour, x: f32, width: f32, [lo, high]: [f32; 2], n: usize) {
    if !s.near() {
        return;
    }
    s.block(tone(c, -30), [x - 0.1, 0., 0.3, width], lo, lo + high);
    let n = n / s.steps(1, 2, 4);
    for i in 0..n {
        let z = width * ((i as f32 + 0.5) / n as f32 - 0.5);
        let line = [
            (0.24 * high, lo),
            (0.17 * high, lo + 0.75 * high),
            (0.1 * high, lo + 0.78 * high),
            (0.1 * high, lo + 0.96 * high),
        ];
        s.post(c, Vec2::new(x - 0.7, z), &line, s.steps(6, 4, 3));
    }
}

/// The middle of a front between two towers: its door, the wall over it and its rose window.
struct Middle {
    /// The face's place along `x`, how deep the front is and how wide.
    x: f32,
    deep: f32,
    wide: f32,
    /// The door's width and height, and the top of the wall round it.
    door: [f32; 2],
    porch: f32,
    top: f32,
    /// The rose window's middle and radius.
    rose: [f32; 2],
}

fn middle(s: &mut Site, look: Look, m: Middle) {
    portal(
        s,
        look,
        Vec2::new(m.x, 0.),
        m.door,
        [m.wide, m.porch, m.deep],
    );
    s.block(
        look.stone,
        [m.x + 0.5 * m.deep, 0., m.deep, m.wide],
        m.porch,
        m.top,
    );
    let [y, r] = m.rose;
    s.round_window(
        look.stone,
        [look.pane; 2],
        Vec3::new(m.x, y, 0.),
        Vec2::NEG_X,
        r,
    );
    s.round_window(
        look.stone,
        look.glass,
        Vec3::new(m.x + m.deep + 0.02, y, 0.),
        Vec2::X,
        0.9 * r,
    );
}

/// A pointed gable over a doorway, standing out from a front at `x`.
fn hood(s: &mut Site, c: Colour, x: f32, z: f32, half: f32, [lo, hi]: [f32; 2]) {
    let line = [
        Vec2::new(-half, 0.),
        Vec2::new(half, 0.),
        Vec2::new(0., hi - lo),
    ];
    s.pierced(c, Vec3::new(x - 0.5, lo, z), Vec2::Y, &line, 0.8);
}

pub(super) fn reims(s: &mut Site) {
    let hurt = s.phase == Some("shelled");
    let look = Look {
        stone: if hurt {
            [172, 158, 136]
        } else {
            [214, 200, 168]
        },
        inside: [220, 210, 188],
        roof: if hurt { [150, 116, 84] } else { LEAD },
        pane: PANE,
        glass: if hurt {
            [[176, 186, 196], [150, 160, 172]]
        } else {
            GLASS
        },
        pointed: true,
        pictures: true,
    };
    let c = Church {
        look,
        west: -61.,
        bay: 7.5,
        bays: 9,
        cross: 14.6,
        arm: 30.7,
        wing: 8.,
        choir: 3,
        nave: 7.4,
        side: 16.6,
        chevet: 23.,
        arcade: 16.2,
        aisle: 17.,
        sill: 23.5,
        wall: 39.,
        vault: 38.,
        ridge: 54.,
        facets: 5,
        chapel: 6.,
        flying: 2,
        gallery: true,
        outer: None,
    };
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        let x = -74.;
        middle(
            s,
            look,
            Middle {
                x,
                deep: 14.,
                wide: 15.,
                door: [4.2, 10.5],
                porch: 17.,
                top: 40.,
                rose: [30.5, 6.2],
            },
        );
        hood(s, look.stone, x, 0., 7.4, [15., 25.]);
        for z in [-15.2, 15.2] {
            let p = Vec2::new(x + 7., z);
            let built = s.phase != Some("begun");
            shaft(
                s,
                look,
                p,
                [7., 7.4],
                [if built { 46. } else { 40. }, 11.],
                &[22., 33.][..if built { 2 } else { 1 }],
            );
            shut(s, look, Vec2::new(x, z), [4., 9.]);
            hood(s, look.stone, x, z, 6., [13., 21.]);
            if built {
                top_stage(s, look, p, [5.4, 46., 81.]);
            }
        }
        if s.phase != Some("begun") {
            kings(s, look.stone, x, 45., [41., 5.], 28);
            s.block(look.stone, [x + 7., 0., 14., 15.], 40., 46.6);
        }
        s.roof_end(look.stone, x + 12., 7.4, [39., 53.4], 1.4);
    });
    if !hurt && s.phase != Some("begun") {
        // The angel's spire over the altar.
        let p = Vec2::new(c.stops()[2], 0.);
        s.steep(LEAD, p, [1.5, 53., 74.], 8);
        cross(s, p, 74., 2.);
    }
}

/// The open upper stage of a tower that never got its spire: tall slits between slim corner turrets.
fn top_stage(s: &mut Site, look: Look, p: Vec2, [r, lo, hi]: [f32; 3]) {
    s.post(tone(look.stone, -8), p, &[(r, lo), (r, hi - 3.)], 8);
    for k in 0..4 {
        let out = Vec2::from_angle(0.5 * PI * k as f32);
        s.light(
            DARK,
            point(p + out * r * 0.93, lo + 2.),
            out,
            [0.5 * r, 0.72 * (hi - lo)],
            true,
        );
        let q = p + Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * 1.2 * r;
        s.post(look.stone, q, &[(0.27 * r, lo), (0.27 * r, hi - 1.)], 8);
    }
    s.block(look.stone, [p.x, p.y, 2.1 * r, 2.1 * r], hi - 3., hi);
}

pub(super) fn amiens(s: &mut Site) {
    let look = Look {
        stone: [200, 188, 166],
        inside: [222, 214, 196],
        roof: SLATE,
        pane: PANE,
        glass: [[66, 96, 170], [172, 170, 176]],
        pointed: true,
        pictures: true,
    };
    let c = Church {
        look,
        west: -63.,
        bay: 7.9,
        bays: 7,
        cross: 14.6,
        arm: 34.,
        wing: 8.6,
        choir: 4,
        nave: 7.3,
        side: 16.2,
        chevet: 21.,
        arcade: 18.4,
        aisle: 20.,
        sill: 27.,
        wall: 43.3,
        vault: 42.3,
        ridge: 56.,
        facets: 7,
        chapel: 4.4,
        flying: 2,
        gallery: true,
        outer: None,
    };
    let late = s.phase != Some("begun");
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        let x = -72.;
        middle(
            s,
            look,
            Middle {
                x,
                deep: 9.,
                wide: 14.6,
                door: [4.4, 11.],
                porch: 17.6,
                top: 46.,
                rose: [38.6, 5.5],
            },
        );
        hood(s, look.stone, x, 0., 7.2, [16., 24.5]);
        kings(s, look.stone, x, 44., [27., 4.6], 22);
        for (z, top) in [(-14.6, 67.), (14.6, 61.)] {
            let p = Vec2::new(x + 4.5, z);
            let top = if late { top } else { 34. };
            shaft(
                s,
                look,
                p,
                [4.5, 7.2],
                [top, 9.],
                &[33.5, 46.][..if late { 2 } else { 0 }],
            );
            s.light(
                DARK,
                Vec3::new(x - 0.02, 19., z),
                Vec2::NEG_X,
                [9., 7.],
                true,
            );
            shut(s, look, Vec2::new(x, z), [3.8, 9.]);
            hood(s, look.stone, x, z, 6., [13.4, 21.]);
            if late {
                s.taper(SLATE, [p.x, p.y, 8.6, 13.6], top, top + 4., [1., 6.]);
            }
        }
        if late {
            s.block(look.stone, [x + 4.5, 0., 7., 15.], 46., 49.);
        }
        // The painted saints of the doors.
        if s.phase == Some("begun") {
            for (i, z) in [-14.6_f32, 0., 14.6].into_iter().enumerate() {
                let c = [[60, 92, 160], [176, 62, 48], [72, 128, 84]][i];
                s.light(c, Vec3::new(x - 0.4, 12.4, z), Vec2::NEG_X, [3., 3.4], true);
            }
        }
    });
    let mid = Vec2::new(0.5 * (c.stops()[0] + c.stops()[1]), 0.);
    if late {
        s.steep(SLATE, mid, [3.2, 54., 109.], 8);
        cross(s, mid, 109., 3.);
    }
}

pub(super) fn bourges(s: &mut Site) {
    let look = Look {
        stone: [210, 200, 176],
        inside: [222, 214, 194],
        roof: SLATE,
        pane: PANE,
        glass: GLASS,
        pointed: true,
        pictures: true,
    };
    let c = Church {
        look,
        west: -50.,
        bay: 7.,
        bays: 12,
        cross: 0.,
        arm: 0.,
        wing: 0.,
        choir: 0,
        nave: 7.5,
        side: 14.,
        chevet: 14.,
        arcade: 20.,
        aisle: 21.6,
        sill: 26.,
        wall: 38.2,
        vault: 37.2,
        ridge: 53.,
        facets: 5,
        chapel: 2.6,
        flying: 2,
        gallery: true,
        outer: Some([20.5, 9.6]),
    };
    let fallen = s.phase == Some("built");
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        let x = -61.;
        portal(s, look, Vec2::new(x, 0.), [4.6, 11.], [15., 18., 10.5]);
        s.block(look.stone, [x + 5.2, 0., 10.4, 15.], 18., 42.);
        // One great window of many lights, with a round one at its head.
        s.light(
            look.pane,
            Vec3::new(x, 20.5, 0.),
            Vec2::NEG_X,
            [11.6, 19.],
            true,
        );
        s.round_window(
            look.stone,
            [look.pane; 2],
            Vec3::new(x - 0.1, 33.4, 0.),
            Vec2::NEG_X,
            4.,
        );
        s.light(
            look.glass[0],
            Vec3::new(-50.5, 22., 0.),
            Vec2::X,
            [11., 15.],
            true,
        );
        s.roof_end(look.stone, x + 6., 7.8, [42., 52.8], 1.2);
        for side in [-1., 1.] {
            for (z, half, top) in [(11.6_f32, 4., 24.), (21., 5.5, 53.)] {
                let north = side < 0. && z > 15.;
                let top = if !north {
                    top
                } else if fallen {
                    47.
                } else {
                    65.
                };
                let p = Vec2::new(x + 5.2, side * z);
                let rows: &[f32] = if z < 15. {
                    &[14.]
                } else if north && !fallen {
                    &[14., 26., 39., 52.]
                } else {
                    &[14., 26., 39.]
                };
                shaft(s, look, p, [5.2, half], [top, 8.], rows);
                shut(s, look, Vec2::new(x, side * z), [0.62 * half, 8.]);
                hood(s, look.stone, x, side * z, 0.95 * half, [11.6, 17.]);
            }
        }
        // The great pier that holds up the south tower, and the arch across to it.
        s.block(look.stone, [x + 5., 32., 8., 6.], 0., 30.);
        s.taper(SLATE, [x + 5., 32., 8.4, 6.4], 30., 34., [1., 1.]);
        s.block(look.stone, [x + 5., 28., 3., 4.], 20., 26.);
    });
}

pub(super) fn strasbourg(s: &mut Site) {
    let phase = s.phase;
    let look = Look {
        stone: [190, 128, 104],
        inside: [204, 158, 132],
        roof: COPPER,
        pane: PANE,
        glass: [[46, 92, 128], [170, 60, 46]],
        pointed: true,
        pictures: true,
    };
    let c = Church {
        look,
        west: -40.,
        bay: 8.8,
        bays: 7,
        cross: 14.6,
        arm: 28.,
        wing: 0.,
        choir: 0,
        nave: 8.2,
        side: 19.4,
        chevet: 8.2,
        arcade: 17.2,
        aisle: 19.,
        sill: 22.,
        wall: 33.6,
        vault: 32.6,
        ridge: 43.,
        facets: 5,
        chapel: 0.,
        flying: 1,
        gallery: true,
        outer: None,
    };
    let done = phase != Some("begun");
    s.with_finish(Finish::Stone, |s| {
        c.build(s);
        let x = -55.;
        middle(
            s,
            look,
            Middle {
                x,
                deep: 15.,
                wide: 17.,
                door: [4.4, 11.5],
                porch: 18.,
                top: if done { 66. } else { 44. },
                rose: [32.4, 6.9],
            },
        );
        hood(s, look.stone, x, 0., 6., [16., 25.]);
        for z in [-17., 17.] {
            let p = Vec2::new(x + 7.5, z);
            let top = if done { 66. } else { 44. };
            shaft(
                s,
                look,
                p,
                [7.5, 8.6],
                [top, 14.],
                &[24., 46.][..if done { 2 } else { 1 }],
            );
            shut(s, look, Vec2::new(x, z), [4., 10.]);
            hood(s, look.stone, x, z, 5.6, [14., 22.]);
        }
        if s.full() {
            // Stone strings that hang in front of the wall like a harp.
            for i in 0..34 {
                let z = 50. * ((i as f32 + 0.5) / 34. - 0.5);
                if z.abs() > 8.2 {
                    let p = |y: f32| Vec3::new(x - 0.8, y, z);
                    s.rod(look.stone, p(23.), p(41.), 0.12);
                    if done {
                        s.rod(look.stone, p(45.), p(62.), 0.12);
                    }
                }
            }
        }
        if done {
            s.block(tone(look.stone, -12), [x + 7.5, 0., 16., 53.], 65.6, 67.4);
            north_spire(s, look, Vec2::new(x + 7.5, -17.));
        }
    });
    let mid = Vec2::new(0.5 * (c.stops()[0] + c.stops()[1]), 0.);
    if matches!(phase, Some("now")) {
        s.post(look.stone, mid, &[(9., 34.), (9., 47.)], 8);
        for i in 0..8 {
            let out = radial(2 * i + 1, 16);
            s.light(DARK, point(mid + out * 8.4, 38.), out, [3., 7.], false);
        }
        s.steep(COPPER, mid, [9.6, 47., 58.], 8);
    } else {
        s.post(COPPER, mid, &[(8.6, 36.), (7.4, 45.), (0., 50.)], 8);
    }
}

/// The one spire: an open eight-sided stage among four winding stairs, then a pyramid of steps.
fn north_spire(s: &mut Site, look: Look, p: Vec2) {
    let stone = look.stone;
    s.post(tone(stone, -10), p, &[(6.2, 67.), (6.2, 99.)], 8);
    for k in 0..8 {
        let out = radial(2 * k + 1, 16);
        s.light(DARK, point(p + out * 5.8, 70.), out, [2.7, 24.], true);
    }
    for k in 0..4 {
        let q = p + Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * 7.8;
        s.post(stone, q, &[(1.5, 67.), (1.5, 100.), (0., 105.)], 6);
    }
    let n = 7;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (r, y) = (6.6 * (1. - t) + 0.7, 99. + 34. * t);
        s.post(stone, p, &[(r, y), (0.86 * r, y + 4.9)], 8);
        for k in 0..s.steps(8, 4, 0) {
            let q = p + radial(k, s.steps(8, 4, 1)) * 0.98 * r;
            s.steep(stone, q, [0.42, y + 2., y + 7.], 4);
        }
    }
    s.steep(stone, p, [1.3, 133., 139.], 8);
    cross(s, p, 138.8, 2.8);
}
