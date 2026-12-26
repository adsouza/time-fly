//! Baltimore's towers: the shot tower, the clock tower that advertised a headache cure, the
//! five-sided World Trade Center, and the lighthouse that came ashore.
use super::letters::Lettering;
use super::*;

const BUFF: Colour = [190, 168, 124];
const BUFF_TRIM: Colour = [206, 188, 150];
const BOTTLE: Colour = [40, 84, 190];
const LABEL: Colour = [214, 220, 230];
const CONCRETE: Colour = [196, 190, 178];
const PANE: Colour = [52, 60, 66];
const IRON_RED: Colour = [164, 44, 36];

/// The Phoenix Shot Tower (1828): 234 feet of brick, plumb for the first fifty and drawn in a
/// little at a time above, with battlements. Lead was dropped inside it to make shot.
pub(super) fn shot_tower(s: &mut Site) {
    const TOP: f32 = 71.4;
    s.turn(
        TOWN_BRICK,
        [0., 0.],
        &[(6.7, 0.), (6.6, 15.), (4.5, 65.4), (4.9, 66.2), (4.9, 70.2)],
    );
    s.turn(STONE, [0., 0.], &[(6.95, 0.), (6.95, 1.)]);
    let merlons = s.steps(16, 8, 0);
    for i in (0..2 * merlons).step_by(2) {
        let p = radial(i, 2 * merlons) * 4.6;
        s.set_down(p.into(), radial(i, 2 * merlons).to_angle(), |s| {
            s.block(TOWN_BRICK, [0., 0., 0.5, 1.], 70.2, TOP);
        });
    }
    if !s.near() {
        s.turn(TOWN_BRICK, [0., 0.], &[(4.7, 70.2), (4.7, TOP - 0.6)]);
        return;
    }
    // One small window over another, up two sides, and the door.
    for (k, y) in [9., 17.5, 26., 34.5, 43., 51.5, 60.]
        .into_iter()
        .enumerate()
    {
        let r = if y < 15. {
            6.65
        } else {
            6.6 - 2.1 * (y - 15.) / 50.4
        };
        for way in if k % 2 == 0 {
            [0., PI]
        } else {
            [PI / 2., -PI / 2.]
        } {
            s.set_down([0., 0.], way, |s| {
                s.block(MARBLE, [r - 0.05, 0., 0.3, 1.5], y - 0.35, y);
                s.block(DARK, [r - 0.15, 0., 0.3, 1.], y, y + 1.9);
            });
        }
    }
    s.block(DARK, [0., 6.55, 1.8, 0.4], 1., 3.6);
}

/// The Emerson Bromo-Seltzer Tower (1911): fifteen storeys of buff brick after the Palazzo
/// Vecchio's, four clocks 24 feet across that spell the medicine's name in place of the hours,
/// and until 1936 a blue bottle 51 feet high turning over them.
pub(super) fn bromo_seltzer(s: &mut Site) -> Option<()> {
    let bottle = match s.phase? {
        "bottle" => true,
        "clocks" => false,
        _ => return None,
    };
    const SHAFT: f32 = 58.;
    const CROWN: f32 = 74.;
    const TOP: f32 = 88.;
    s.block(BUFF_TRIM, [0., 0., 12.6, 12.6], 0., 7.);
    s.block(BUFF, [0., 0., 11.6, 11.6], 7., SHAFT);
    // The clocks sit in a crown that leans out over the shaft on corbels.
    s.taper(
        BUFF_TRIM,
        [0., 0., 11.6, 11.6],
        SHAFT,
        SHAFT + 2.6,
        [13.2, 13.2],
    );
    s.block(BUFF, [0., 0., 13., 13.], SHAFT + 2.6, CROWN);
    s.block(BUFF_TRIM, [0., 0., 13.4, 13.4], CROWN, CROWN + 0.7);
    s.block(BUFF, [0., 0., 7.4, 7.4], CROWN, 82.);
    s.taper(BUFF_TRIM, [0., 0., 7.4, 7.4], 82., 83.4, [8.8, 8.8]);
    s.block(BUFF, [0., 0., 8.6, 8.6], 83.4, 86.4);
    for quarter in 0..4 {
        s.set_down([0., 0.], quarter as f32 * PI / 2., |s| {
            bromo_side(s, SHAFT, CROWN, TOP)
        });
    }
    if bottle {
        blue_bottle(s, TOP - 1.6);
    } else if s.near() {
        s.beam(METAL, Vec3::Y * 86.4, Vec3::Y * TOP, 0.12);
    }
    Some(())
}

fn bromo_side(s: &mut Site, shaft: f32, crown: f32, top: f32) {
    // Battlements on the crown and on the turret over it.
    for (half, z, y, h) in [(6., 6.4, crown + 0.7, 1.7), (3.8, 4., 86.4, top - 86.4)] {
        let n = s.steps(5, 3, 2);
        for i in 0..n {
            let x = half * (2. * i as f32 / (n - 1) as f32 - 1.);
            s.block(BUFF_TRIM, [x * 0.92, z, 1.2, 0.5], y, y + h);
        }
    }
    let middle = (shaft + crown) / 2. + 1.6;
    let dial = |r: f32, z: f32| -> Vec<Vec3> {
        (0..24)
            .map(|i| Vec3::new(0., middle, z) + (radial(i, 24) * r).extend(0.))
            .collect()
    };
    face(s.m.part(DARK), &dial(4., 6.54), Vec3::Z);
    face(s.m.part(WHITE), &dial(3.66, 6.58), Vec3::Z);
    if !s.near() {
        return;
    }
    // Fourteen storeys of windows, three to a floor.
    for floor in 0..13 {
        let y = 9. + 3.75 * floor as f32;
        for x in [-3.2, 0., 3.2] {
            let pane = [(-0.6, y), (0.6, y), (0.6, y + 2.), (-0.6, y + 2.)];
            face(
                s.m.part(DARK),
                &pane.map(|(u, y)| Vec3::new(x + u, y, 5.86)),
                Vec3::Z,
            );
        }
    }
    s.block(DARK, [0., 6.32, 2.6, 0.1], 0.6, 4.4);
    // Twelve letters stand where the hours would.
    if s.full() {
        let letters = Lettering {
            colour: DARK,
            size: [0.62, 0.86],
            pitch: 0.,
            stroke: 0.07,
        };
        for (i, letter) in "BROMOSELTZER".chars().enumerate() {
            let way = Vec2::from_angle(PI / 2. - TAU * i as f32 / 12.) * 2.95;
            let at = [way.x, middle + way.y - 0.43, 6.64];
            letters.spell(s, &letter.to_string(), at, false);
        }
    }
    let hub = Vec3::new(0., middle, 6.7);
    for hand in [Vec3::new(0.5, 2.3, 0.), Vec3::new(-1.3, 0.8, 0.)] {
        s.rod(DARK, hub, hub + hand, 0.13);
    }
}

fn blue_bottle(s: &mut Site, foot: f32) {
    // 51 feet from its foot to its cork.
    let at = |t: f32| foot + 15.6 * t;
    s.turn(DARK, [0., 0.], &[(2., foot - 0.4), (2., foot + 0.2)]);
    s.turn(
        BOTTLE,
        [0., 0.],
        &[
            (2.9, at(0.01)),
            (2.9, at(0.66)),
            (2.3, at(0.75)),
            (1.2, at(0.8)),
            (1.15, at(0.9)),
            (1.5, at(0.91)),
            (1.5, at(0.96)),
            (0.9, at(0.97)),
            (0.9, at(1.)),
        ],
    );
    s.turn(LABEL, [0., 0.], &[(2.98, at(0.18)), (2.98, at(0.54))]);
}

/// The World Trade Center (1977) by I. M. Pei's office: five equal sides, 405 feet, its corner
/// toward the harbour like a prow.
pub(super) fn trade_center(s: &mut Site) {
    const R: f32 = 22.6;
    const TOP: f32 = 123.5;
    const LOBBY: f32 = 9.;
    let corner = |i: usize| Vec2::from_angle(PI / 2. + TAU * i as f32 / 5.) * R;
    // The corners are notched, with the columns standing in the notches.
    let mut plan = Vec::new();
    for i in 0..5 {
        let [before, here, after] = [corner(i + 4), corner(i), corner(i + 1)];
        plan.push(here.lerp(before, 0.13));
        plan.push(here.lerp((before + after) / 2., 0.12));
        plan.push(here.lerp(after, 0.13));
    }
    let shrunk = |k: f32| plan.iter().map(|p| *p * k).collect::<Vec<_>>();
    s.polygon(PANE, &shrunk(0.78), 0., LOBBY);
    s.polygon(CONCRETE, &plan, LOBBY, TOP - 1.);
    s.polygon(SLATE, &shrunk(0.9), TOP - 1., TOP - 0.7);
    for i in 0..5 {
        let out = corner(i).normalize();
        s.set_down((corner(i) * 0.93).into(), out.to_angle(), |s| {
            s.block(CONCRETE, [0., 0., 2.6, 3.4], 0., TOP);
        });
    }
    if !s.near() {
        // From afar the floors read as one dark sheet a side.
        for i in 0..5 {
            glazed(s, [corner(i), corner(i + 1)], LOBBY + 8., TOP - 6.);
        }
        return;
    }
    let floors = s.steps(27, 27, 1);
    let rise = (TOP - 5. - LOBBY) / floors as f32;
    for floor in 0..floors {
        let y = LOBBY + rise * (floor as f32 + 0.45);
        for i in 0..5 {
            glazed(s, [corner(i), corner(i + 1)], y, y + rise * 0.55);
        }
    }
    s.block(SLATE, [0., 0., 12., 12.], TOP - 0.7, TOP + 0.4);
}

/// A band of panes along the middle of the side from `a` to `b`.
fn glazed(s: &mut Site, [a, b]: [Vec2; 2], lo: f32, hi: f32) {
    let out = ((a + b) / 2.).normalize() * 0.06;
    let [p, q] = [a.lerp(b, 0.15) + out, a.lerp(b, 0.85) + out];
    let ring = [point(p, lo), point(q, lo), point(q, hi), point(p, hi)];
    face(s.m.part(PANE), &ring, point(out, 0.));
}

/// The Seven Foot Knoll Light (1855), which stood on iron screws in the mouth of the Patapsco
/// and since 1988 stands on Pier 5: a red iron drum on legs, under a lantern.
pub(super) fn seven_foot_knoll(s: &mut Site) {
    const DECK: f32 = 3.;
    const EAVES: f32 = 6.9;
    s.turn(PAVED, [0., 0.], &[(8.2, 0.), (8.2, 0.6)]);
    s.turn(IRON_RED, [0., 0.], &[(7.7, DECK - 0.3), (7.7, DECK)]);
    s.turn(IRON_RED, [0., 0.], &[(5.9, DECK), (5.9, EAVES)]);
    s.turn(
        TILE,
        [0., 0.],
        &[(6.6, EAVES), (6.6, EAVES + 0.2), (1.9, 9.)],
    );
    s.turn(IRON_RED, [0., 0.], &[(1.9, 9.), (1.9, 9.2)]);
    s.turn(GLASS, [0., 0.], &[(1.05, 9.2), (1.05, 10.9)]);
    s.turn(TILE, [0., 0.], &[(1.35, 10.9), (0.3, 11.8), (0., 12.2)]);
    let legs = s.steps(8, 8, 4);
    for i in 0..legs {
        let p = radial(i, legs) * 6.2;
        s.beam(IRON_RED, point(p, 0.6), point(p, DECK), 0.17);
        if s.full() {
            let q = radial(i + 1, legs) * 6.2;
            s.rod(IRON_RED, point(p, 0.8), point(q, DECK - 0.4), 0.05);
            s.rod(IRON_RED, point(q, 0.8), point(p, DECK - 0.4), 0.05);
        }
    }
    if !s.near() {
        return;
    }
    // Windows with white frames, and the rails round the gallery and the lantern.
    for i in 0..8 {
        let out = radial(2 * i + 1, 16);
        s.set_down((out * 5.86).into(), out.to_angle(), |s| {
            s.block(WHITE, [0., 0., 0.12, 1.3], DECK + 1., DECK + 3.);
            s.block(DARK, [0.05, 0., 0.12, 1.], DECK + 1.15, DECK + 2.85);
        });
    }
    let n = s.steps(24, 12, 0);
    for (r, foot, h) in [(7.6, DECK, 1.05), (1.85, 9.2, 0.8)] {
        for i in 0..n {
            let [p, q] = [i, i + 1].map(|k| radial(k, n) * r);
            for t in [0.55, 1.] {
                s.rod(DARK, point(p, foot + h * t), point(q, foot + h * t), 0.035);
            }
            s.rod(DARK, point(p, foot), point(p, foot + h), 0.04);
        }
    }
    s.stairs([0., 7.9, 1.6, 2.], 0.6, DECK);
}
