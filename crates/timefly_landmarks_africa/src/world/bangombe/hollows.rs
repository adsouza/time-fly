//! Three caves. People lived in the front of them and bats lived in the back, and they took turns with the door.
use super::*;

/// A cliff with a hole in the bottom. `wide` is half how wide the hole is, `deep` is how far in, `roof` is how high, and `top` is how high the cliff is.
struct Cave {
    half: [f32; 2],
    wide: f32,
    deep: f32,
    roof: f32,
    top: f32,
    rock: Colour,
}

impl Cave {
    /// How far back from the edge of the cliff you are. Less than nothing is still outside.
    fn back(&self, p: Vec2) -> f32 {
        let w = self.wide;
        -p.y - 14. - 5. * (0.05 * p.x).sin() * ease(w + 1., w + 16., p.x.abs())
    }

    fn high(&self, p: Vec2) -> f32 {
        let porch = ease(self.wide + 2., self.wide - 2., p.x.abs())
            * ease(-15. - self.deep, -11. - self.deep, p.y);
        // The top's level just over the door, so the door looks like it belongs to it.
        let by = ease(self.wide + 8., self.wide + 34., p.x.abs());
        let hill = 1. + by * (0.2 * slow(p, 0.05) - 0.2);
        LOW + 2. + self.top * hill * ease(0., 8., self.back(p)) * (1. - porch)
            - 1.5 * ease(20., 60., p.y)
    }

    /// Does all the rock, and says how high the floor is.
    fn build(&self, s: &mut Site, grass: impl Fn(Vec2) -> Colour) -> f32 {
        let (w, d) = (self.wide, self.deep);
        ground(
            s,
            self.half,
            [112, 100],
            |p| self.high(p),
            |p, _, steep| {
                let inside = ease(w + 2., w - 2., p.x.abs())
                    * ease(-10., -14., p.y)
                    * ease(-15. - d, -11. - d, p.y);
                let c = mix(grass(p), tone(self.rock, 4), ease(0.6, 1.3, steep));
                mix(c, [166, 138, 108], inside)
            },
        );
        let y = self.high(Vec2::new(0., -14. - 0.4 * d));
        let n = (2. * w / 8.).round().max(3.) as usize;
        let step = 2. * w / n as f32;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32 * 2. - 1.;
            let sag = 0.3 * self.roof * t * t;
            s.taper(
                tone(self.rock, (k % 3) as i32 * 7 - 7),
                [t * w, -13. - 0.5 * d, step + 0.1, d],
                y + self.roof - sag,
                y + self.top,
                [step + 0.1, d - 3.],
            );
        }
        s.block(
            [56, 48, 46],
            [0., -12.6 - d, 2. * w + 3., 1.4],
            y - 0.6,
            y + self.roof + 0.4,
        );
        for side in [-1., 1.] {
            s.taper(
                tone(self.rock, -6),
                [(w + 2.) * side, -13. - 0.5 * d, 6., d],
                y - 1.,
                y + self.top,
                [5., d - 3.],
            );
        }
        // Lumps, so it isn't a garage.
        for i in 0..9 {
            let t = i as f32 / 4. - 1.;
            let p = Vec2::new((w + 3.) * t, -13.6 - 0.8 * odd(i + 2));
            let r = 2. + 1.2 * odd(i + 6);
            let lip = y + self.roof + 0.9 * r;
            let v = lip + (self.top - self.roof - 2. * r).max(0.) * odd(i + 12);
            s.boulder(tone(self.rock, (i % 3) as i32 * 6 - 4), p, v, r);
        }
        for i in 0..6 {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let p = Vec2::new(side * (w + 2.6 + 4. * odd(i)), -12.8 - 1.6 * odd(i + 3));
            let v = y + 0.8 + 0.74 * self.top * odd(i + 21);
            s.boulder(
                tone(self.rock, (i % 4) as i32 * 5 - 9),
                p,
                v,
                2.6 + odd(i + 8),
            );
        }
        for i in 0..8 {
            let p = Vec2::new((w + 2.) * (2. * odd(i) - 1.), -10. + 4. * odd(i + 9));
            s.boulder(
                tone(self.rock, 8),
                p,
                self.high(p) - 0.3,
                0.6 + 0.7 * odd(i + 4),
            );
        }
        y
    }

    /// Where you mustn't put a tree, because it'd be in the doorway or sticking out of the front.
    fn clear(&self, p: Vec2) -> bool {
        self.back(p) < 9. && p.y < 2.
            || p.x.abs() < self.wide + 7. && p.y > -17. - self.deep && p.y < 46.
    }
}

/// A pot. It's round at the bottom, so it can't stand up by itself and nobody minds.
fn pot(s: &mut Site, p: Vec2, y: f32, k: f32, i: usize) {
    let c: Colour = [[152, 92, 62], [112, 74, 58], [176, 118, 80]][i % 3];
    s.post(
        c,
        p,
        &[
            (0.5 * k, y - 0.1),
            (k, y + 0.7 * k),
            (0.6 * k, y + 1.3 * k),
            (0.75 * k, y + 1.6 * k),
        ],
        8,
    );
}

/// A square hole with string round it. That's how you know it's a clever hole.
fn trench(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32) {
    s.block([92, 74, 60], [x, z, l, w], y - 0.5, y + 0.07);
    for [a, b] in sides([x, z, l + 0.8, w + 0.8]) {
        s.rod(
            WHITE,
            Vec3::new(a.x, y + 0.4, a.y),
            Vec3::new(b.x, y + 0.4, b.y),
            0.05,
        );
        s.block(OAK, [a.x, a.y, 0.12, 0.12], y - 0.2, y + 0.6);
    }
}

/// Dimba. Somebody's made pots and somebody's made very smooth axes, and nobody's quite decided to be a farmer yet.
pub(super) fn dimba(s: &mut Site) {
    let now = s.phase == Some("now");
    let cave = Cave {
        half: [92., 82.],
        wide: 11.,
        deep: 16.,
        roof: 6.,
        top: 15.,
        rock: [156, 148, 134],
    };
    let y = cave.build(s, if now { dry } else { lush });
    if now {
        trench(s, [-4., -19., 3., 2.], y);
        trench(s, [3., -17., 2., 2.], y);
        folk(s, &[(-6.5, -18.), (-2., -16.5), (5., -18.4)], y);
        for i in 0..6 {
            let p = Vec2::new(-56. + 11. * i as f32, 36. + 6. * odd(i));
            hut(s, p, cave.high(p) - 0.1, 2.6);
        }
    } else {
        fire(s, Vec2::new(-2., -9.), y);
        for i in 0..11 {
            let p = Vec2::new(4. + 4. * odd(i), -20. + 7. * odd(i + 30));
            pot(s, p, y, 0.3 + 0.2 * odd(i + 5), i);
        }
        folk(
            s,
            &[
                (-4., -11.),
                (0., -11.4),
                (-5., -8.),
                (3.4, -13.),
                (-7., -17.),
                (1., -6.),
            ],
            y,
        );
        // That's for rubbing an axe on. It takes ages, and then you've got a shiny axe, and then you don't want to use it.
        s.boulder([142, 140, 138], Vec2::new(-7.6, -14.6), y - 0.3, 0.8);
    }
    wood(
        s,
        cave.half,
        if now { 50 } else { 110 },
        11.,
        |p| cave.high(p),
        |p| cave.clear(p) || now && p.y > 28.,
    );
}

/// Matupi. They were making teeny tiny stone knives in here before nearly anybody, and then it got trees all over it.
pub(super) fn matupi(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let cave = Cave {
        half: [98., 88.],
        wide: 3.2,
        deep: 9.,
        roof: 7.,
        top: 22.,
        rock: [136, 134, 124],
    };
    let old = phase == "old";
    let y = cave.build(s, if old { dry } else { litter });
    if old {
        fire(s, Vec2::new(0., -11.), y);
        folk(
            s,
            &[
                (-2.4, -11.),
                (2.2, -11.4),
                (-1.6, -7.6),
                (5., -5.),
                (-0.6, -17.),
                (1.4, -7.),
            ],
            y,
        );
        for i in 0..14 {
            let p = Vec2::new(-46. + 84. * odd(i), 34. + 24. * odd(i + 20));
            let b = Beast {
                coat: [176, 128, 84],
                size: [1.9, 1.2, 0.56],
                horns: 0.6,
            };
            beast(s, b, p, 0.6 + odd(i), cave.high(p));
        }
        for i in 0..s.steps(18, 18, 9) {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(80., 70.) * (0.55 + 0.45 * odd(i));
            if !cave.clear(p) {
                thorn(s, p, cave.high(p), 6. + 3. * odd(i + 2));
            }
        }
        let p = Vec2::new(-24., -52.);
        bush(s, p, cave.high(p), 11., 2);
        return;
    }
    if phase == "dig" {
        trench(s, [0.4, -17., 3.2, 3.2], y);
        folk(
            s,
            &[
                (-2., -14.),
                (1.6, -14.2),
                (0.4, -17.4),
                (-2., -6.),
                (0., -5.),
            ],
            y,
        );
        for i in 0..3 {
            super::super::grassland::tent(
                s,
                [202, 186, 142],
                Vec2::new(-10. + 9. * i as f32, 22.),
                cave.high(Vec2::new(0., 22.)),
            );
        }
    } else {
        folk(s, &[(-2., 4.), (-0.4, 5.)], y);
    }
    forest(s, cave.half, 120, |p| cave.high(p), |p| cave.clear(p));
}

/// Pahon, at Lastoursville. There's a million bats. I've had a go at counting and they won't keep still.
pub(super) fn pahon(s: &mut Site) {
    let now = s.phase == Some("now");
    let cave = Cave {
        half: [106., 94.],
        wide: 17.,
        deep: 22.,
        roof: 9.,
        top: 21.,
        rock: [172, 164, 148],
    };
    let y = cave.build(s, litter);
    // The ceiling goes up in steps, like stairs for somebody upside down.
    for k in 0..4 {
        let t = k as f32;
        s.block(
            tone(cave.rock, 10 - 6 * k),
            [-11. + 7. * t, -25., 6.4, 14.],
            y + 7.4 - 0.5 * (k % 2) as f32,
            y + 10.,
        );
    }
    // There they go. It's breakfast. It's always breakfast at tea time if you're a bat.
    if s.near() {
        for i in 0..s.steps(150, 60, 0) {
            let t = odd(i);
            let p = Vec3::new(
                -2. + 46. * t + 9. * (odd(i + 500) - 0.5) * (1. + t),
                y + 5. + 17. * t + 5. * (odd(i + 900) - 0.5),
                -14. + 50. * t + 8. * (odd(i + 1300) - 0.5),
            );
            let w = 0.5 + 0.3 * odd(i + 70);
            let a = Vec3::new((6. * t).cos(), 0.35, (6. * t).sin()) * w;
            s.rod(DARK, p - a * Vec3::new(1., -1., 1.), p, 0.1);
            s.rod(DARK, p, p + a, 0.1);
        }
    }
    if now {
        folk(s, &[(-7., -6.), (-5.6, -5.), (-8., -4.), (4., -18.)], y);
    } else {
        // They're hiding. Wongo said no, and a lot of other people said no too, and this was a good place to say it from.
        fire(s, Vec2::new(-8., -20.), y);
        for i in 0..16 {
            let p = Vec2::new(-14. + 20. * odd(i), -26. + 13. * odd(i + 40));
            folk(s, &[(p.x, p.y)], y);
        }
        for i in 0..5 {
            pot(
                s,
                Vec2::new(9. + odd(i) * 4., -26. + 2. * i as f32),
                y,
                0.34,
                i,
            );
        }
    }
    forest(s, cave.half, 130, |p| cave.high(p), |p| cave.clear(p));
}
