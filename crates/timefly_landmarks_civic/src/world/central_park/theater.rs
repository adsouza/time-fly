//! The Delacorte Theater, where Shakespeare has been free every summer since 1962: a horseshoe of
//! seats open to the sky, with Turtle Pond and the castle behind its stage.
//!
//! The model's `+x` runs from the stage out over the middle of the seats, away from the pond.
use super::*;

const SEATS: Colour = [58, 98, 78];
const RISER: Colour = [142, 142, 136];
const WOOD: Colour = [150, 116, 84];
const OLD_WALL: Colour = [104, 98, 84];
const REDWOOD: Colour = [148, 92, 62];
const STEEL: Colour = [118, 124, 128];
const STAGE: Colour = [120, 94, 70];

/// Where the rows start and end, as angles round the stage from uptown toward Fifth Avenue.
const ARC: [f32; 2] = [-1.99, 0.52];
/// The stage's middle from the landmark's own.
const STAGE_AT: [f32; 2] = [-18., 0.];

pub(super) fn delacorte(s: &mut Site) {
    s.placed(STAGE_AT.into(), -0.5 * (ARC[0] + ARC[1]), |s| {
        let y = GRASS;
        let timber = s.phase == Some("timber");
        rows(s);
        walls(s, timber);
        // The thrust stage and the boards behind it.
        s.with_finish(Finish::Planking, |s| {
            s.ring(STAGE, Vec2::ZERO, [0., 11.6], 0., y + 1.5);
        });
        let back = 0.5 * (ARC[0] + ARC[1]) + PI;
        s.placed(Vec2::from_angle(back) * 11., back, |s| {
            s.with_finish(Finish::Timber, |s| {
                // A plain two-storey set: posts, a gallery and a stair.
                s.block(WOOD, [0., 0., 2.6, 17.], y + 4., y + 4.25);
                for z in [-8., -4.8, -1.6, 1.6, 4.8, 8.] {
                    s.block(WOOD, [-1.1, z, 0.25, 0.25], y + 1.5, y + 7.2);
                    s.block(WOOD, [1.1, z, 0.25, 0.25], 0., y + 7.2);
                }
                s.block(WOOD, [0., 0., 2.8, 17.4], y + 7.2, y + 7.4);
                s.block(WOOD, [-1.1, 0., 0.12, 16.], y + 5., y + 5.12);
            });
        });
        for (a, high) in [
            (ARC[0] - 0.09, 17.),
            (-1.45, 19.),
            (-0.04, 19.),
            (ARC[1] + 0.09, 17.),
        ] {
            tower(s, Vec2::from_angle(a) * 35.6, high);
        }
        // The dressing rooms behind the seats.
        let house = [13.6, -31.8 - 12.4, 18., 8.5];
        let c = if timber { REDWOOD } else { OLD_WALL };
        s.with_finish(Finish::Timber, |s| s.block(c, house, 0., y + 6.));
        s.block(STEEL, [house[0], house[1], 18.6, 9.1], y + 6., y + 6.3);
    });
}

fn rows(s: &mut Site) {
    let y = GRASS;
    let n = s.steps(13, 8, 4);
    let cuts = s.steps(20, 12, 8);
    for i in 0..n {
        let share = i as f32 / n as f32;
        let (r, deep) = (14.4 + 17.8 * share, 17.8 / n as f32);
        let high = y + 1.4 + 5.0 * share;
        s.arc(RISER, Vec2::ZERO, [r, deep], ARC, cuts, [0., high]);
        if !s.near() {
            continue;
        }
        // Seats in five blocks between the aisles.
        let wide = (ARC[1] - ARC[0]) / 5.;
        for k in 0..5 {
            let from = ARC[0] + wide * k as f32 + 0.6 / r;
            let to = from + wide - 1.2 / r;
            let mid = r + 0.55 * deep;
            s.arc(
                SEATS,
                Vec2::ZERO,
                [mid, 0.45],
                [from, to],
                cuts / 5,
                [high, high + 0.42],
            );
            s.arc(
                SEATS,
                Vec2::ZERO,
                [mid + 0.42, 0.1],
                [from, to],
                cuts / 5,
                [high + 0.4, high + 0.86],
            );
        }
    }
}

fn walls(s: &mut Site, timber: bool) {
    let y = GRASS;
    let cuts = s.steps(26, 14, 8);
    let c = if timber { REDWOOD } else { OLD_WALL };
    s.with_finish(Finish::Timber, |s| {
        s.arc(c, Vec2::ZERO, [32.3, 0.4], ARC, cuts, [0., y + 7.5]);
        for a in ARC {
            let way = Vec2::from_angle(a);
            for k in 0..6 {
                let (r0, r1) = (14.4 + 3. * k as f32, 17.4 + 3. * k as f32);
                s.strip(
                    c,
                    [way * r0, way * r1],
                    [0., y + 2.4 + 0.85 * k as f32],
                    0.3,
                );
            }
        }
        // The sound and light booth over the last row.
        s.arc(
            c,
            Vec2::ZERO,
            [29.6, 3.],
            [-0.92, -0.52],
            s.steps(4, 2, 1),
            [y + 6.4, y + 9.3],
        );
    });
    if timber {
        // Since 2025: boards from the city's old water tanks that lean out into a canopy.
        let slats = s.steps(84, 40, 12);
        for i in 0..slats {
            let a = ARC[0] + (ARC[1] - ARC[0]) * (i as f32 + 0.5) / slats as f32;
            let way = Vec2::from_angle(a);
            let c = if i % 3 == 0 { [126, 76, 52] } else { REDWOOD };
            s.rod(c, point(way * 32.9, y), point(way * 34.6, y + 8.2), 0.16);
        }
        s.arc(
            REDWOOD,
            Vec2::ZERO,
            [31.4, 3.4],
            ARC,
            cuts,
            [y + 8.1, y + 8.4],
        );
    }
    if s.near() {
        for a in [-1.7, -1.1, -0.3, 0.25] {
            let wall = Wall::round(Vec2::ZERO, 32.72, a, s.lod);
            wall.pane(
                s.m.part(DARK),
                Opening::new(0., 2.6, y, y + 3., Head::Flat),
                0.04,
            );
        }
    }
}

/// A lattice mast for the lights.
fn tower(s: &mut Site, at: Vec2, high: f32) {
    let y = GRASS;
    let legs = [[-0.6, -0.6], [0.6, -0.6], [0.6, 0.6], [-0.6, 0.6]].map(|d| at + Vec2::from(d));
    for leg in legs {
        s.beam(STEEL, point(leg, 0.), point(leg, y + high), 0.07);
    }
    if s.near() {
        let n = s.steps(12, 6, 0);
        for i in 0..n {
            let (a, b) = (
                y + high * i as f32 / n as f32,
                y + high * (i + 1) as f32 / n as f32,
            );
            for k in 0..4 {
                s.rod(STEEL, point(legs[k], a), point(legs[(k + 1) % 4], b), 0.04);
            }
        }
    }
    for i in 0..3 {
        let p = at - at.normalize() * 0.9;
        let up = y + high - 0.7 - 1.1 * i as f32;
        s.block([44, 46, 50], [p.x, p.y, 0.8, 0.8], up, up + 0.6);
    }
}
