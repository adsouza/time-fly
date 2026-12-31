//! Charlemagne's chapel at Aachen: eight sides inside sixteen, the first great dome north of the Alps for
//! centuries. A choir of glass went up beside it, a fluted cap over it, and a tower before it. `+x` is the
//! altar, and the middle of the octagon is the middle of the model.
use super::*;

const STONE: Colour = [168, 154, 134];
const PALE: Colour = [198, 186, 162];
const LOOK: Look = Look {
    stone: PALE,
    inside: [218, 208, 186],
    roof: SLATE,
    pane: PANE,
    glass: [[80, 112, 178], [176, 70, 68]],
    pointed: true,
    pictures: true,
};
/// The choir of 1414: walls that are almost all window.
const CHOIR: Church = Church {
    look: LOOK,
    west: 15.,
    bay: 6.4,
    bays: 0,
    cross: 0.,
    arm: 0.,
    wing: 0.,
    choir: 3,
    nave: 6.8,
    side: 6.8,
    chevet: 6.8,
    arcade: 4.,
    aisle: 4.6,
    sill: 5.6,
    wall: 32.,
    vault: 32.4,
    ridge: 42.,
    facets: 7,
    chapel: 0.,
    flying: 0,
    gallery: false,
    outer: None,
};
/// How far the sixteen sides and the eight are from the middle, and the tops of their walls.
const OUTER: f32 = 16.2;
const INNER: f32 = 8.6;
const AISLE: f32 = 16.;
const DRUM: f32 = 30.;

pub(super) fn cathedral(s: &mut Site) {
    let gothic = s.phase != Some("chapel");
    let tower = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        rotunda(s);
        if gothic {
            CHOIR.build(s);
            // The wall where the choir stands higher than the chapel.
            s.block(PALE, [14.6, 0., 1., 14.4], 0., CHOIR.wall);
            s.roof_end(PALE, 14.6, 7.2, [CHOIR.wall, CHOIR.ridge], 1.);
            chapels(s);
        } else {
            // The first, small choir.
            s.block(STONE, [18.6, 0., 7., 8.], 0., 12.);
            s.taper(LEAD, [18.8, 0., 7.4, 8.6], 12., 16., [7., 0.3]);
            atrium(s);
        }
        west(s, tower);
    });
    if s.phase == Some("chapel") || s.phase == Some("choir") {
        s.steep(LEAD, Vec2::ZERO, [INNER + 0.8, DRUM, DRUM + 9.], 8);
        cross(s, Vec2::ZERO, DRUM + 9., 2.);
    } else {
        cap(s);
    }
}

fn sided(n: usize, r: f32) -> Vec<Vec2> {
    (0..n)
        .map(|i| Vec2::from_angle(2. * PI * (i as f32 + 0.5) / n as f32) * r)
        .collect()
}

fn rotunda(s: &mut Site) {
    s.polygon(STONE, &sided(16, OUTER), 0., AISLE);
    let n = s.steps(16, 16, 8);
    s.post(
        LEAD,
        Vec2::ZERO,
        &[(OUTER + 0.4, AISLE), (INNER, AISLE + 4.4)],
        n,
    );
    s.polygon(STONE, &sided(8, INNER), AISLE, DRUM);
    if s.near() {
        s.polygon(PALE, &sided(8, INNER + 0.5), DRUM - 0.8, DRUM);
        s.polygon(PALE, &sided(16, OUTER + 0.35), AISLE - 0.7, AISLE);
    }
    for i in 0..16 {
        let v = Vec2::from_angle(2. * PI * i as f32 / 16.);
        let far = OUTER * (PI / 16.).cos();
        for (y, h) in [(3., 3.2), (9.4, 4.)] {
            s.light(PANE, point(v * far, y), v, [1.7, h], false);
        }
    }
    for i in 0..8 {
        let v = Vec2::from_angle(2. * PI * i as f32 / 8.);
        let far = INNER * (PI / 8.).cos();
        s.light(PANE, point(v * far, 22.4), v, [1.9, 5.], false);
    }
    for v in sided(8, INNER) {
        s.block(PALE, [v.x, v.y, 0.8, 0.8], AISLE + 2., DRUM);
    }
}

/// The dome's high cap since the fire of 1656: sixteen folds that swell, draw in, and carry a lantern.
fn cap(s: &mut Site) {
    let n = s.steps(16, 12, 8);
    let y = DRUM;
    let line = [
        (INNER + 0.6, y),
        (INNER + 0.9, y + 3.),
        (INNER - 0.4, y + 8.),
        (INNER - 3., y + 12.4),
        (3., y + 15.6),
        (2., y + 17.),
    ];
    s.post(SLATE, Vec2::ZERO, &line, n);
    for i in 0..if s.near() { n } else { 0 } {
        // The ribs between the folds.
        for w in line.windows(2) {
            let v = radial(i, n);
            let at = |(r, y): (f32, f32)| point(v * (r + 0.05), y);
            s.rod(tone(SLATE, 26), at(w[0]), at(w[1]), 0.2);
        }
    }
    for i in 0..8 {
        // Gables stand round its foot, one to a side.
        let v = Vec2::from_angle(2. * PI * i as f32 / 8.);
        s.placed(v * (INNER - 1.2), facing(v), |s| {
            s.block(STONE, [0., 0., 5.4, 2.4], y - 0.4, y + 2.6);
            s.taper(SLATE, [0., 0., 5.8, 2.6], y + 2.6, y + 6., [0.2, 2.6]);
        });
    }
    s.post(
        SLATE,
        Vec2::ZERO,
        &[
            (1.7, y + 17.),
            (1.7, y + 21.),
            (2.2, y + 21.2),
            (0.2, y + 25.),
        ],
        8,
    );
    cross(s, Vec2::ZERO, y + 25., 2.);
}

/// The west front, where the emperor could show himself in the great niche; it grew into a tower.
fn west(s: &mut Site, tower: bool) {
    let x = -20.;
    let top = if tower { 44. } else { 21. };
    s.block(STONE, [x, 0., 9.6, 10.], 0., top);
    for side in [-1., 1.] {
        let p = Vec2::new(x + 0.6, side * 7.);
        s.post(STONE, p, &[(3., 0.), (3., 22.)], s.steps(14, 10, 6));
        s.steep(SLATE, p, [3.3, 22., 27.], s.steps(14, 10, 6));
    }
    let front = x - 4.8;
    s.light(
        tone(STONE, -30),
        Vec3::new(front, 7.6, 0.),
        Vec2::NEG_X,
        [6., 11.],
        false,
    );
    s.light(
        PANE,
        Vec3::new(front - 0.06, 9.4, 0.),
        Vec2::NEG_X,
        [3.2, 7.],
        false,
    );
    // The doors that people call the wolf's: bronze, and as old as the chapel.
    s.light(
        OAK,
        Vec3::new(front, LOW, 0.),
        Vec2::NEG_X,
        [2.8, 4.4],
        false,
    );
    if !tower {
        s.taper(SLATE, [x, 0., 10.2, 10.6], top, top + 6., [9., 0.3]);
        return;
    }
    let p = Vec2::new(x, 0.);
    for y in [23., 33.6] {
        s.louvres(p, 4.95, [2., 2., y, 8.], true);
        s.block(PALE, [x, 0., 10.4, 10.8], y - 1.6, y - 0.9);
    }
    s.block(PALE, [x, 0., 10.6, 11.], top, top + 1.4);
    corners(s, PALE, p, 5., 1.5, [0., top + 2., top + 8.]);
    s.post(STONE, p, &[(4.2, top), (4., top + 7.)], 8);
    s.steep(SLATE, p, [4.6, top + 7., 72.], 8);
    cross(s, p, 72., 2.);
}

/// The chapels that stand round the octagon like smaller churches.
fn chapels(s: &mut Site) {
    for (p, r, hi) in [
        (Vec2::new(5., 20.4), 5., 17.),
        (Vec2::new(-10., 19.), 4.4, 15.),
        (Vec2::new(4., -20.6), 5.2, 18.),
        (Vec2::new(-11., -19.), 4.2, 14.),
    ] {
        s.post(PALE, p, &[(r, 0.), (r, hi)], 8);
        s.steep(SLATE, p, [r + 0.4, hi, hi + 7.], 8);
        for i in 0..8 {
            let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
            if v.dot(p) > 0. {
                let at = point(p + v * r * (PI / 8.).cos(), 3.4);
                s.light(PANE, at, v, [1.8, 0.62 * hi], true);
            }
        }
    }
}

/// The court before the chapel, with a walk round it, where a pine cone of bronze was the fountain.
fn atrium(s: &mut Site) {
    s.block(FLAGS, [-42., 0., 36., 26.], 0., LOW);
    for side in [-1., 1.] {
        s.block(STONE, [-42., side * 14., 36., 5.], 0., 7.);
        s.taper(LEAD, [-42., side * 14., 36.4, 5.6], 7., 9.4, [36.4, 0.3]);
        for i in 0..7 {
            let at = Vec3::new(-57. + 5. * i as f32, LOW, side * 11.5);
            s.light(DARK, at, Vec2::new(0., -side), [2.8, 4.6], false);
        }
    }
    s.block(STONE, [-61., 0., 3., 33.], 0., 8.);
    s.light(
        DARK,
        Vec3::new(-62.5, LOW, 0.),
        Vec2::NEG_X,
        [3.4, 5.4],
        false,
    );
    s.post(PALE, Vec2::new(-42., 0.), &[(2., LOW), (2., 1.5)], 12);
    s.post(
        COPPER,
        Vec2::new(-42., 0.),
        &[(0.3, 1.5), (0.5, 1.9), (0., 2.9)],
        8,
    );
}
