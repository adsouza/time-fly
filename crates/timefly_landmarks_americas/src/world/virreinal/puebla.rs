//! Puebla's cathedral. It was opened with no towers, got one, and then waited ninety years for the other.
use super::*;

const GREY: Colour = [146, 142, 140];
const PALE_STONE: Colour = [212, 206, 196];
const TILE_YELLOW: Colour = [206, 168, 84];
const FRONT: f32 = -48.;

pub(super) fn cathedral(s: &mut Site) {
    let towers = match s.phase {
        Some("bare") => 0,
        Some("one") => 1,
        _ => 2,
    };
    // Low chapels, higher aisles and a high middle, in the shape of a cross.
    body(s, [GREY, PALE_STONE], [FRONT + 12., 49.], [0., 25.], 13.);
    body(s, [GREY, PALE_STONE], [FRONT + 2., 48.], [0., 16.], 18.);
    body(s, [GREY, PALE_STONE], [FRONT + 1., 47.], [0., 7.5], 24.);
    body(s, [GREY, PALE_STONE], [4., 20.], [0., 24.5], 24.);
    dome(
        s,
        [GREY, TILE_YELLOW],
        Vec2::new(12., 0.),
        7.6,
        [24.6, 6., 8.],
    );
    dome(
        s,
        [GREY, TILE_YELLOW],
        Vec2::new(40., 0.),
        4.,
        [24.6, 2.4, 4.],
    );
    // The front: five doors' worth of wall and the middle one in white.
    s.block(GREY, [FRONT + 1.5, 0., 3., 25.], 0., 25.);
    cornice(s, PALE_STONE, [FRONT + 1.5, 0., 3., 25.], 25.);
    Front {
        x: FRONT,
        z: 0.,
        wide: 6.4,
        rows: &[10., 18.5, 25.],
        stone: PALE_STONE,
        columns: 2,
    }
    .build(s);
    for z in [-9.6, 9.6] {
        Front {
            x: FRONT,
            z,
            wide: 2.7,
            rows: &[8.],
            stone: PALE_STONE,
            columns: 1,
        }
        .build(s);
    }
    for (i, z) in [-19.2, 19.2].into_iter().enumerate() {
        let p = Vec2::new(FRONT + 6.5, z);
        if i < towers {
            Tower {
                at: p,
                half: 6.6,
                foot: 30.,
                wall: GREY,
                trim: PALE_STONE,
                tiers: &[Tier(5.9, 11., 2), Tier(5., 9.4, 2)],
                bells: i == 0,
                cap: (TILE_YELLOW, 6.),
            }
            .build(s);
            if s.near() {
                for y in [8., 16., 24.] {
                    pane(s, PANE, point(p - 6.6 * Vec2::X, y), Vec2::NEG_X, [1., 2.2]);
                }
            }
        } else {
            s.block(GREY, [p.x, p.y, 13.2, 13.2], 0., 27.);
            s.block(PALE_STONE, [p.x, p.y, 13.8, 13.8], 26.6, 27.3);
        }
    }
    // The sacristy on the south side.
    s.block(GREY, [18., 32.5, 44., 14.], 0., 10.);
    cornice(s, PALE_STONE, [18., 32.5, 44., 14.], 10.);
    dome(
        s,
        [GREY, TILE_YELLOW],
        Vec2::new(30., 32.),
        4.6,
        [10.6, 2.6, 4.4],
    );
    yard(s, s.phase == Some("fence"));
    folk(
        s,
        &[
            (-62., 3.),
            (-63., 1.),
            (-58., -14.),
            (-20., -34.),
            (-18., -35.),
            (20., -33.),
        ],
        0.7,
    );
}

/// The raised court, with statues on its fence in the end.
fn yard(s: &mut Site, fence: bool) {
    s.block(PAVING, [0., -34., 144., 18.], 0., 0.7);
    s.block(PAVING, [-60., 7., 24., 66.], 0., 0.7);
    if !fence {
        return;
    }
    let post = |s: &mut Site, p: Vec2| {
        s.block(GREY, [p.x, p.y, 1.2, 1.2], 0., 3.4);
        s.figure(PALE_STONE, p, 3.4, 2.);
    };
    for i in 0..13 {
        post(s, Vec2::new(-71. + 11.8 * i as f32, -42.4));
    }
    for i in 1..8 {
        post(s, Vec2::new(-71., -42.4 + 11.8 * i as f32));
    }
    for y in [1., 2.8] {
        s.beam(
            DARK,
            Vec3::new(-71., y, -42.4),
            Vec3::new(70.6, y, -42.4),
            0.07,
        );
        for [a, b] in [[-42.4, -7.], [7., 40.2]] {
            s.beam(DARK, Vec3::new(-71., y, a), Vec3::new(-71., y, b), 0.07);
        }
    }
    for i in 0..6 {
        laurel(s, Vec2::new(-46. + 20. * i as f32, -39.), 7.);
    }
}
