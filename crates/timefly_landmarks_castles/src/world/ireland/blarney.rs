//! Blarney: a tall keep on a knob of rock, with a slim older tower at one corner and a parapet that
//! leans out over its wall all the way round. The famous stone is in the south side of that parapet. `+x`
//! is east by north and `+z` south by east.
use super::*;

const ROCK: Colour = [168, 164, 150];
/// Where the castle stands in the landmark's own frame.
const AT: Vec2 = Vec2::new(-7., -4.);
/// The head of the rock under the castle.
const TOP: f32 = 5.;
/// The keep, and the slim tower at its corner.
const KEEP: [f32; 4] = [-0.8, 0.8, 11.4, 18.];
const SLIM: [f32; 4] = [-4.7, -9.6, 6.4, 6.4];
/// The foot of the parapet's brackets, and the parapet's own foot and head.
const BRACKETS: f32 = 27.4;
const PARAPET: f32 = 29.;
const HEAD: f32 = 30.8;

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase.unwrap_or("today").to_owned();
    s.placed(AT, 0., |s| {
        rock(s);
        s.with_finish(Finish::Stone, |s| {
            let stone = if phase == "maccarthy" { NEW } else { OLD };
            let roofed = phase == "maccarthy" || phase == "court";
            keep(s, stone, roofed);
            outworks(s, stone, phase == "maccarthy");
            match phase.as_str() {
                "court" => court(s),
                "burnt" => burnt(s),
                "today" => bow(s, OLD, [TOP, 6.2], false),
                _ => {}
            }
            if phase != "maccarthy" {
                belvedere(s, phase == "court");
            }
        });
        if phase == "burnt" || phase == "today" {
            let side = Wall::new([KEEP[0] - 0.5 * KEEP[2], 2.], [-1., 0.], s.lod);
            ivy(
                s,
                side,
                [-6., 3.],
                [TOP, if phase == "burnt" { 22. } else { 12. }],
            );
        }
        for (x, z, h) in [
            (-22., 22., 11.),
            (-15., 30., 9.),
            (34., 22., 12.),
            (45., 8., 10.),
            (-24., -14., 12.),
            (38., -24., 11.),
        ] {
            if phase != "maccarthy" {
                s.tree(Vec2::new(x, z), 0., h);
            }
        }
    });
}

/// A grassy rise to the south, and bare ledges of limestone where it breaks off to the north.
fn rock(s: &mut Site) {
    let flat: Vec<_> = (0..24)
        .map(|k| {
            let v = radial(k, 24);
            Vec2::new(5. + 19. * v.x, -3. + 16.5 * v.y) * (1. + 0.05 * (k as f32 * 2.7).sin())
        })
        .collect();
    let height = |p: Vec2| -> f32 {
        let d = beyond(&flat, p);
        if d <= 0. {
            return TOP;
        }
        let north = ((-p.y - 4.) / 16.).clamp(0., 1.);
        let reach = 24. - 16. * north;
        let t = d / reach + 0.12 * rough(p) * (0.4 * d).min(1.);
        let t = t.clamp(0., 1.2);
        let smooth = t.min(1.);
        let gentle = 1. - smooth * smooth * (3. - 2. * smooth) - 0.4 * (t - smooth);
        let fall = 2. * t;
        let ledge = fall.floor() + (2. * fall.fract()).min(1.);
        TOP * (gentle + north * (1. - 0.5 * ledge - gentle)) - 0.25 * t
    };
    let middle = Vec2::new(5., 5.);
    s.placed(middle, 0., |s| {
        hill(s, Vec2::new(44., 34.), 1.9, |p| height(p + middle));
    });
    for k in 0..s.steps(16, 9, 5) {
        let a = PI * (1.02 + 0.06 * k as f32);
        let far = 1. + 0.3 * spread(k + 3);
        let p = Vec2::new(5. + 22. * far * a.cos(), -3. + 19. * far * a.sin());
        s.boulder(ROCK, p, height(p) - 0.3, 0.8 + 1.4 * spread(k * 3));
    }
}

/// Battered walls round an empty shaft; a roof and floors while there was a lord to live there.
fn keep(s: &mut Site, c: Colour, roofed: bool) {
    let [x, z, l, w] = KEEP;
    s.taper(c, [x, z, l + 2.4, w + 2.4], TOP - 0.5, TOP + 9., [l, w]);
    let sill = TOP + 8.9;
    let t = 2.;
    let (a, b) = (0.5 * (l - t), 0.5 * (w - t));
    let sides = [
        (
            [Vec2::new(x - a, z - b - 1.), Vec2::new(x - a, z + b + 1.)],
            3,
        ),
        (
            [Vec2::new(x + a, z - b - 1.), Vec2::new(x + a, z + b + 1.)],
            3,
        ),
        (
            [Vec2::new(x - a + 1., z - b), Vec2::new(x + a - 1., z - b)],
            1,
        ),
        (
            [Vec2::new(x - a + 1., z + b), Vec2::new(x + a - 1., z + b)],
            2,
        ),
    ];
    for (line, n) in sides {
        let long = line[0].distance(line[1]);
        for (lo, hi) in [(sill, 20.4), (20.4, BRACKETS + 1.)] {
            let holes: Vec<_> = bays(long - 2., n)
                .map(|u| Opening::new(u, 1.3, lo + 1.4, lo + 4., Head::Pointed))
                .collect();
            let wall = Pierced {
                line,
                thick: t,
                y: [lo, hi],
            };
            wall.build(s, c, &holes);
        }
    }
    if roofed {
        s.block(DARK, [x, z, l - 2. * t, w - 2. * t], sill, BRACKETS);
        s.gabled(SHINGLE, [x, z, l - 2.2, w - 2.4], [PARAPET, 34.]);
    }
    let [x, z, l, w] = SLIM;
    s.taper(c, [x, z, l + 1.2, w + 1.2], TOP - 0.5, TOP + 7., [l, w]);
    s.block(c, SLIM, TOP + 6.9, BRACKETS + 1.);
    for (wall, _) in Wall::sides(SLIM, s.lod) {
        for y in [9., 13.4, 17.8, 22.2] {
            s.window(
                [DARK, DRESSED],
                wall,
                Opening::new(-0.6, 0.5, y, y + 1.5, Head::Pointed),
            );
        }
    }
    let door = Wall::new([KEEP[0] + 0.5 * KEEP[2], 5.], [1., 0.], s.lod);
    s.window(
        [DARK, DRESSED],
        door,
        Opening::new(0., 1.8, TOP, TOP + 3.1, Head::Pointed),
    );
    parapet(s, c, KEEP);
    parapet(s, c, SLIM);
}

/// The parapet stands on brackets a full stride out from the wall, with a gap behind it to drop
/// things through; its teeth are big steps.
fn parapet(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4]) {
    let out = 0.85;
    let (a, b) = (0.5 * l + out, 0.5 * w + out);
    if s.near() {
        for (wall, len) in Wall::sides([x, z, l, w], s.lod) {
            for u in bays(len, (len / 1.5).round() as usize) {
                let part = s.m.part(c);
                wall.rib(part, [u - 0.26, u + 0.26], [BRACKETS, PARAPET - 0.7], 0.45);
                wall.rib(part, [u - 0.26, u + 0.26], [PARAPET - 0.8, PARAPET], out);
            }
        }
    }
    let t = 0.6;
    let ring = [
        Vec2::new(x - a, z - b),
        Vec2::new(x + a, z - b),
        Vec2::new(x + a, z + b),
        Vec2::new(x - a, z + b),
    ];
    for i in 0..4 {
        let [p, q] = [ring[i], ring[(i + 1) % 4]];
        s.walling(c, [p, q], t, [PARAPET, HEAD]);
        stepped(s, c, [p, q], HEAD, 1.9);
    }
}

/// The outer walls: whole and toothed at first, then a stretch and one round tower.
fn outworks(s: &mut Site, c: Colour, whole: bool) {
    let guard = Vec2::new(49., -15.4);
    let n = s.steps(14, 9, 6);
    if whole {
        let ring = [
            [-24., -16.],
            [-24., 30.],
            [10., 36.],
            [50., 24.],
            [49., -15.4],
            [28., -28.],
        ];
        for w in ring.windows(2) {
            let ends = [Vec2::from(w[0]), Vec2::from(w[1])];
            s.walling(c, ends, 1.1, [0., 4.4]);
            stepped(s, c, ends, 4.4, 1.1);
        }
        for p in [ring[1], ring[3], ring[5]] {
            s.post(c, p.into(), &[(2.4, 0.), (2.2, 6.8)], n);
        }
        s.gabled(SHINGLE, [26., 14., 15., 7.], [3.4, 6.8]);
        s.block(LIMEWASH, [26., 14., 14., 6.], 0., 3.5);
    } else {
        s.walling(
            c,
            [Vec2::new(-26., -25.), Vec2::new(-14., -21.6)],
            0.9,
            [0., 3.2],
        );
    }
    s.post(c, guard, &[(2.3, 0.), (2., 8.2)], n);
    if s.near() {
        s.arc(c, guard, [1.5, 0.5], [0., TAU], n, [8.1, 9.]);
        for y in [2.6, 5.4] {
            s.light(
                DARK,
                point(guard + Vec2::Y * 2.1, y),
                Vec2::Y,
                [0.4, 1.1],
                false,
            );
        }
    }
}

/// The rounded end of the vanished house, with tall windows looking over the river.
fn bow(s: &mut Site, c: Colour, [lo, high]: [f32; 2], whole: bool) {
    let (p, r) = (Vec2::new(13., -14.8), 4.5);
    let n = s.steps(12, 8, 6);
    for i in 0..n {
        let a = PI + PI * (i as f32 + 0.5) / n as f32;
        let half = 0.5 * PI / n as f32;
        let gap = !whole && i % 4 == 2;
        let top = lo
            + if whole {
                high
            } else {
                high * (0.72 + 0.4 * spread(i * 5 + 1))
            };
        if gap && s.near() {
            s.arc(
                c,
                p,
                [r - 0.8, 0.8],
                [a - half, a + half],
                1,
                [lo, lo + 1.4],
            );
            s.arc(
                c,
                p,
                [r - 0.8, 0.8],
                [a - half, a + half],
                1,
                [lo + 4., top],
            );
        } else {
            s.arc(c, p, [r - 0.8, 0.8], [a - half, a + half], 1, [lo, top]);
        }
        if whole && i % 2 == 0 {
            let wall = Wall::round(p, r, a, s.lod);
            for y in [1.1, 4.8, 8.8, 12.3] {
                let o = Opening::new(0., 1.1, lo + y, lo + y + 2.2, Head::Pointed);
                s.window([DARK, DRESSED], wall, o);
            }
        }
    }
    if whole {
        s.post(c, p, &[(r - 0.7, lo), (r - 0.7, lo + high - 0.4)], n);
    }
}

/// The Court: a Gothick house of the 1700s built against the old keep, all points and pinnacles.
fn court(s: &mut Site) {
    let rect = [12.6, -3.6, 13.6, 19.];
    let high = 15.2;
    let c = LIMEWASH;
    s.block(c, rect, TOP - 0.5, TOP + high);
    let floors = [
        (TOP + 1.1, TOP + 3.4, Head::Pointed),
        (TOP + 4.8, TOP + 7.5, Head::Pointed),
        (TOP + 8.8, TOP + 11.2, Head::Pointed),
        (TOP + 12.3, TOP + 14.1, Head::Pointed),
    ];
    s.windows([DARK, DRESSED], rect, &floors, [3.2, 1.2]);
    s.course(DRESSED, rect, [TOP + high - 0.6, TOP + high], 0.25);
    crown(s, c, rect, TOP + high, 1.3);
    s.hipped(
        SLATE,
        [rect[0], rect[1], 11.6, 17.],
        [TOP + high, TOP + high + 2.6],
    );
    bow(s, c, [TOP, high + 0.8], true);
    let [x, z, l, w] = rect;
    for i in [-1., 1.] {
        for k in [-1., 1.] {
            let p = Vec2::new(x + i * 0.5 * l, z + k * 0.5 * w);
            s.post(
                DRESSED,
                p,
                &[(0.7, TOP), (0.7, TOP + high + 1.6), (0., TOP + high + 4.8)],
                8,
            );
        }
    }
    let door = Wall::new([x, z + 0.5 * w], [0., 1.], s.lod);
    s.window(
        [OAK, DRESSED],
        door,
        Opening::new(0., 2., TOP, TOP + 3.4, Head::Pointed),
    );
}

/// The Court after its fire: walls with nothing in them.
fn burnt(s: &mut Site) {
    let c = [176, 164, 146];
    let [x0, x1, z0, z1] = [6.6, 18.6, -12.4, 5.2];
    let lines = [
        ([Vec2::new(x1, z0), Vec2::new(x1, z1)], 5, 9.),
        ([Vec2::new(x0, z1), Vec2::new(x1, z1)], 3, 7.4),
    ];
    for (line, n, high) in lines {
        let long: f32 = line[0].distance(line[1]);
        for (k, lo) in [TOP - 0.3, TOP + 4.4].into_iter().enumerate() {
            let holes: Vec<_> = bays(long, n)
                .map(|u| Opening::new(u, 1.3, lo + 1.1, lo + 3.7, Head::Pointed))
                .collect();
            let hi = if k == 0 { TOP + 4.4 } else { TOP + high };
            let wall = Pierced {
                line,
                thick: 0.9,
                y: [lo, hi],
            };
            wall.build(s, c, &holes);
        }
        let mid = 0.5 * (line[0] + line[1]);
        let size = (line[1] - line[0]).abs().max(Vec2::splat(0.9));
        s.broken(c, [mid.x, mid.y, size.x, size.y], TOP + high - 0.1, 1.8);
    }
    s.strewn(c, [12.6, -4., 9., 14.], TOP, s.steps(26, 14, 6), 1.1);
    bow(s, c, [TOP, 10.6], false);
}

/// The house's round stair, which ends in a little open lantern.
fn belvedere(s: &mut Site, whole: bool) {
    let p = Vec2::new(20.8, -6.9);
    let c = if whole { LIMEWASH } else { OLD };
    let n = s.steps(16, 10, 6);
    let top = TOP + 15.2;
    s.post(c, p, &[(2.2, TOP - 1.), (2.2, top)], n);
    for k in 0..6 {
        let v = radial(k, 6) * 1.8;
        s.block(c, [p.x + v.x, p.y + v.y, 0.55, 0.55], top, top + 2.4);
    }
    s.post(c, p, &[(2.4, top + 2.3), (2.4, top + 3.)], n);
    s.arc(c, p, [1.9, 0.5], [0., TAU], n, [top + 2.9, top + 3.7]);
    for (k, y) in [2.4, 6.6, 10.8].into_iter().enumerate() {
        let wall = Wall::round(p, 2.2, 0.5 + 0.8 * k as f32, s.lod);
        s.window(
            [DARK, DRESSED],
            wall,
            Opening::new(0., 0.8, TOP + y, TOP + y + 1.9, Head::Pointed),
        );
    }
}
