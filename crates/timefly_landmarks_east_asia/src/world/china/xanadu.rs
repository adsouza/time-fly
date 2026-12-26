//! Shangdu, called Xanadu: the pavilion at the north end of Kublai's palace, and the round house
//! of gilt cane that could be taken down and carried off. `+z` is south.
use super::*;

const STEPPE: Colour = [128, 136, 82];
const BRICK: Colour = [150, 146, 136];
const MARBLE: Colour = [222, 218, 206];
const GOLD: Colour = [212, 164, 70];
const GREEN: Colour = [70, 124, 92];
const FELT: Colour = [234, 230, 218];
const CANE: Colour = [206, 170, 86];
const DUST: Colour = [170, 152, 112];
/// The top of the stone-faced mound.
const HIGH: f32 = 8.;

pub(super) fn pavilion(s: &mut Site) {
    let palace = s.phase == Some("palace");
    s.block(STEPPE, [0., 0., 152., 118.], 0., LOW);
    if !palace {
        ruin(s);
        return;
    }
    podium(s, BRICK);
    let look = Look {
        post: [164, 58, 46],
        wall: [196, 96, 72],
        tile: GREEN,
    };
    // The great hall: three floors, each a little smaller.
    let mut y = HIGH;
    let floors = [
        [0., -28., 44., 24.],
        [0., -28., 36., 18.],
        [0., -28., 28., 13.],
    ];
    for (i, &at) in floors.iter().enumerate() {
        let [x, z, l, w] = at;
        if i < 2 {
            s.block(look.wall, [x, z - 0.2, l, w - 0.4], y, y + 7.);
            if s.near() {
                for k in 0..=8 {
                    let u = x + l * (k as f32 / 8. - 0.5);
                    let p = Vec2::new(u, z + 0.5 * w + 1.6);
                    s.post(
                        look.post,
                        p,
                        &[(0.36, y), (0.32, y + 4.9)],
                        s.steps(8, 6, 4),
                    );
                    if k < 8 {
                        let u = u + l / 16.;
                        s.block(LIME, [u, z + 0.5 * w - 0.3, l / 13., 0.12], y + 1., y + 3.8);
                    }
                }
            }
            s.block(look.post, [x, z, l + 3.8, w + 3.8], y + 4.8, y + 5.4);
            let half = 0.5 * Vec2::new(l, w) + 3.6;
            let inner = Vec2::new(l, w) - 1.2;
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(
                    GREEN,
                    [x, z, 2. * half.x, 2. * half.y],
                    y + 5.4,
                    y + 7.6,
                    [inner.x, inner.y],
                );
            });
            s.block(GOLD, [x, z, inner.x + 0.5, inner.y + 0.5], y + 7.3, y + 7.9);
            y += 7.6;
        } else {
            s.hall(Look { tile: GOLD, ..look }, at, y, 7, [4.6, 5.2]);
        }
    }
    // Side halls on the arms, and a watch pavilion at each arm's end.
    for side in [-1., 1.] {
        s.placed(Vec2::new(side * 53., -2.), -side * 0.5 * PI, |s| {
            s.hall(look, [0., 0., 34., 13.], HIGH, 7, [4.4, 3.6]);
        });
        let p = Vec2::new(side * 53., 25.);
        s.block(look.wall, [p.x, p.y, 8., 8.], HIGH, HIGH + 5.);
        s.swept_roof(GREEN, p, Vec2::splat(6.4), 0.5, [HIGH + 5., 4.]);
    }
    for i in 0..s.steps(24, 24, 8) {
        let u = 80. * (i as f32 / (s.steps(24, 24, 8) - 1) as f32 - 0.5);
        s.block(MARBLE, [u, -8.4, 0.4, 0.4], HIGH, HIGH + 1.4);
    }
    s.block(MARBLE, [0., -8.4, 80., 0.16], HIGH + 0.3, HIGH + 1.1);
    cane_house(s, Vec2::new(0., 30.));
    for (i, &(x, z)) in [(-24., 40.), (24., 40.), (-32., 22.), (32., 22.)]
        .iter()
        .enumerate()
    {
        tent(s, Vec2::new(x, z), 3.4 + 0.5 * (i % 2) as f32);
    }
}

/// The mound: a block with an arm at each end that comes forward, like a seat.
fn podium(s: &mut Site, c: Colour) {
    s.taper(c, [0., -26., 137., 38.], 0., HIGH, [135., 36.]);
    for side in [-1., 1.] {
        s.taper(c, [side * 54., 8., 28., 56.], 0., HIGH, [26., 54.]);
        // Ramps up in front.
        let foot = Vec3::new(side * 16., LOW, 10.);
        s.climb(MARBLE, foot, Vec3::new(side * 16., HIGH, -7.6), 6., 0.);
    }
}

/// The house of gilded cane on dragon posts, held up by two hundred silk ropes.
fn cane_house(s: &mut Site, p: Vec2) {
    let r = 7.4;
    s.post(MARBLE, p, &[(r + 1.4, 0.), (r + 1.4, LOW + 0.3)], 16);
    for i in 0..12 {
        let q = p + radial(i, 12) * r;
        s.post(
            GOLD,
            q,
            &[(0.26, LOW + 0.2), (0.2, LOW + 4.2)],
            s.steps(7, 5, 4),
        );
        // The dragon's head and claws hold up the eaves.
        let head = point(p + radial(i, 12) * (r + 0.6), LOW + 4.1);
        s.rod(GOLD, point(q, LOW + 3.8), head, 0.22);
        if s.near() {
            let far = point(p + radial(i, 12) * (r + 4.2), LOW);
            s.rod([196, 60, 60], head, far, 0.05);
        }
    }
    let y = LOW + 4.;
    let roof = [
        (r + 1.2, y),
        (r + 0.6, y + 0.8),
        (5., y + 2.6),
        (2.4, y + 4.),
        (0., y + 4.8),
    ];
    s.post(CANE, p, &roof, s.steps(24, 14, 9));
    s.post(GOLD, p, &[(0.5, y + 4.4), (0.7, y + 5.2), (0., y + 6.2)], 7);
}

/// A white felt tent.
fn tent(s: &mut Site, p: Vec2, r: f32) {
    let y = LOW - 0.1;
    let line = [
        (r, y),
        (r, y + 1.9),
        (0.62 * r, y + 2.8),
        (0.14 * r, y + 3.4),
        (0., y + 3.5),
    ];
    s.post(FELT, p, &line, s.steps(18, 11, 7));
    if s.near() {
        s.block([176, 74, 54], [p.x, p.y + r, 1.1, 0.16], y, y + 1.6);
    }
}

/// The mound after the fire: grass over it, its brick showing, and stones where posts stood.
fn ruin(s: &mut Site) {
    podium(s, DUST);
    s.block(STEPPE, [0., -26., 126., 32.], HIGH - 0.5, HIGH + 0.2);
    for (i, &[x, z, l, w]) in [
        [0., -28., 44., 24.],
        [-53., -2., 13., 34.],
        [53., -2., 13., 34.],
    ]
    .iter()
    .enumerate()
    {
        s.block(BRICK, [x, z, l, w], HIGH - 0.4, HIGH + 0.9);
        for k in 0..s.steps(20, 14, 6) {
            let u = Vec2::new(spread(k * 5 + i), spread(k * 11 + i)) - 0.5;
            let h = 1.1 + 0.8 * spread(k + 3);
            s.block(
                MARBLE,
                [x + u.x * (l - 2.), z + u.y * (w - 2.), 0.9, 0.9],
                HIGH,
                HIGH + h,
            );
        }
    }
    // A cairn on the highest spot, as the herders make them.
    let p = Vec2::new(8., -30.);
    let y = HIGH + 0.8;
    let cairn = [(3., y), (2.4, y + 1.2), (1.2, y + 2.4), (0., y + 3.2)];
    s.post(GRANITE, p, &cairn, 9);
    s.beam(TIMBER, point(p, y + 2.), point(p, y + 5.4), 0.08);
}
