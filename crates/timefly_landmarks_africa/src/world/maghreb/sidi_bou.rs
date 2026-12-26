//! Sidi Bou Saïd on its cape over the sea near Carthage: a saint's tomb, then a village of summer
//! houses, all white, whose doors and window cages are all one blue.
//!
//! `+x` is east, `+z` south. The outlines are the real ones.
use super::sidi_bou_plan::{Kind, PLAN};
use super::*;

const GREY_WOOD: Colour = [132, 112, 88];
const COBBLES: Colour = [178, 168, 148];

pub(super) fn village(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    if stage == "tomb" {
        tomb(s);
        return;
    }
    let paint = if stage == "village" { GREY_WOOD } else { BLUE };
    s.block(COBBLES, [-3., -3., 90., 86.], 0., LOW);
    s.with_finish(Finish::Whitewash, |s| {
        for (i, (kind, plan)) in PLAN.iter().enumerate() {
            let line: Vec<_> = plan
                .iter()
                .map(|p| Vec2::new(p[0] as f32, p[1] as f32) * 0.1)
                .collect();
            match kind {
                Kind::House => house(s, &line, i, paint),
                Kind::Cafe => cafe(s, &line, paint),
                Kind::Mosque => mosque(s, &line, paint),
            }
        }
    });
    // Bougainvillea and small trees in the corners.
    const GREEN: [[f32; 2]; 8] = [
        [-21., 1.],
        [18., -3.],
        [-12., 36.],
        [12., 24.],
        [-36., 20.],
        [-20., 9.],
        [2., 40.],
        [22., 26.],
    ];
    for (i, p) in GREEN.into_iter().take(s.steps(8, 5, 0)).enumerate() {
        s.tree(p.into(), LOW, 3.4 + spread(i));
    }
}

/// The hill of 1231: a dome over the saint, a hut for his people, and thorns.
fn tomb(s: &mut Site) {
    s.block([146, 144, 98], [0., 0., 90., 90.], 0., LOW);
    s.with_finish(Finish::Whitewash, |s| {
        s.block(LIMEWASH, [30., 10., 7., 7.], 0., 4.6);
        s.cupola(LIMEWASH, Vec2::new(30., 10.), 4.6, 3.1, 3.);
        s.panel(GREY_WOOD, Vec2::new(30., 13.5), Vec2::Y, [1.1, 2.1], LOW);
        townhouse(s, [GYPSUM, GREY_WOOD], [18., 12., 9., 5.], [LOW, 3.], 3);
        s.room(
            GYPSUM,
            [22., 9., 26., 18.],
            0.5,
            [0., 2.],
            [[0.; 2], [0.; 2], [0.; 2], [2.4, 1.9]],
        );
    });
    for i in 0..s.steps(16, 10, 5) {
        let p = Vec2::new(80. * (spread(i * 3) - 0.5), 80. * (spread(i * 5) - 0.5));
        if p.distance(Vec2::new(26., 10.)) > 18. {
            s.tree(p, LOW, 2.6 + 2. * spread(i * 7));
        }
    }
}

fn house(s: &mut Site, line: &[Vec2], seed: usize, paint: Colour) {
    let top = 5.4 + 2.6 * spread(seed * 3);
    s.polygon(LIMEWASH, line, 0., top);
    if !s.near() {
        return;
    }
    let mut k = 0;
    each_side(line, |a, b, out| {
        k += 1;
        let long = a.distance(b);
        rim(s, [a, b], out, top);
        if long < 4. {
            return;
        }
        let mid = a.lerp(b, 0.5);
        match (seed + k) % 3 {
            0 => door(s, mid, out, paint),
            1 => cage(s, mid, out, paint, 3.1),
            _ => window(s, mid, out, paint, 3.4),
        }
        if long > 8. {
            window(s, a.lerp(b, 0.2), out, paint, 3.4);
        }
    });
    let mid = line.iter().sum::<Vec2>() / line.len() as f32;
    if spread(seed * 7) > 0.62 {
        s.cupola(LIMEWASH, mid, top, 1.7, 1.5);
    }
}

/// A low wall round a roof.
fn rim(s: &mut Site, [a, b]: [Vec2; 2], out: Vec2, y: f32) {
    let way = b - a;
    s.placed(0.5 * (a + b) - out * 0.15, way.to_angle(), |s| {
        s.block(LIMEWASH, [0., 0., way.length(), 0.3], y, y + 0.7);
    });
}

/// A studded door under a round arch of yellow stone.
fn door(s: &mut Site, p: Vec2, out: Vec2, paint: Colour) {
    for (c, w, h, d) in [(HONEY_STONE, 2.2, 3.2, 0.), (paint, 1.5, 2.8, 0.07)] {
        let line = arch(w, h, false, s.steps(6, 3, 2));
        s.relief(c, point(p + out * d, LOW), out, &line, 0.07);
    }
}

const HONEY_STONE: Colour = [218, 186, 128];

fn window(s: &mut Site, p: Vec2, out: Vec2, paint: Colour, y: f32) {
    pane(s, paint, point(p, y), out, [1., 1.4]);
    pane(s, NIGHT, point(p + out * 0.03, y + 0.2), out, [0.6, 1.]);
}

/// A wooden cage over a window, from which one can see the street and not be seen.
fn cage(s: &mut Site, p: Vec2, out: Vec2, paint: Colour, y: f32) {
    s.placed(p, facing(out), |s| {
        s.block(paint, [0., 0.4, 1.7, 0.8], y, y + 2.);
        s.taper(paint, [0., 0.4, 1.9, 0.9], y + 2., y + 2.5, [1.2, 0.3]);
    });
}

/// The Café des Nattes, up its steps, with a striped arch over the door.
fn cafe(s: &mut Site, line: &[Vec2], paint: Colour) {
    let top = 7.;
    s.polygon(LIMEWASH, line, 0., top);
    each_side(line, |a, b, out| {
        if s.near() {
            rim(s, [a, b], out, top);
            if out.x > -0.5 && a.distance(b) > 5. {
                window(s, a.lerp(b, 0.3), out, paint, 4.2);
                cage(s, a.lerp(b, 0.7), out, paint, 3.8);
            }
        }
    });
    s.placed(Vec2::new(-6.4, 3.), facing(Vec2::new(-0.958, 0.286)), |s| {
        s.block(COBBLES, [0., 1.3, 7., 2.8], 0., 2.4);
        s.climb(
            COBBLES,
            Vec3::new(0., 0., 6.6),
            Vec3::new(0., 2.4, 2.7),
            4.4,
            0.,
        );
        let red = [178, 62, 52];
        for i in 0..6 {
            let c = if i % 2 == 0 { red } else { LIMEWASH };
            for x in [-1.4, 1.4] {
                s.block(
                    c,
                    [x, 0.4, 0.5, 0.5],
                    2.4 + 0.45 * i as f32,
                    2.85 + 0.45 * i as f32,
                );
            }
        }
        s.bay(
            LIMEWASH,
            Vec2::new(0., 0.4),
            5.1,
            [2.3, 6., 6.7],
            [1., 0.5],
            false,
        );
        s.panel(paint, Vec2::new(0., 0.1), Vec2::Y, [1.5, 2.6], 2.4);
    });
}

/// The mosque over the saint's tomb, with its white minaret.
fn mosque(s: &mut Site, line: &[Vec2], paint: Colour) {
    s.polygon(LIMEWASH, line, 0., 5.6);
    each_side(line, |a, b, out| {
        if s.near() {
            rim(s, [a, b], out, 5.6);
            if a.distance(b) > 9. {
                door(s, a.lerp(b, 0.4), out, paint);
                window(s, a.lerp(b, 0.8), out, paint, 3.);
            }
        }
    });
    s.cupola(LIMEWASH, Vec2::new(30., 4.), 5.6, 3.2, 3.);
    s.cupola(LIMEWASH, Vec2::new(31., 11.), 5.6, 2., 1.9);
    let tower = Minaret {
        at: Vec2::new(33., 19.5),
        wide: 3.4,
        lo: 0.,
        hi: 15.,
        wall: LIMEWASH,
        net: GYPSUM,
        band: paint,
    };
    tower.build(s);
    let y = tower.crown();
    s.taper(
        GLAZE,
        [tower.at.x, tower.at.y, 2., 2.],
        y,
        y + 1.5,
        [0.1, 0.1],
    );
}
