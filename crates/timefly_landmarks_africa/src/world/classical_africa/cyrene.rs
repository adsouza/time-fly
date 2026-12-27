//! The temple of Zeus at Cyrene, as long as the Parthenon, facing east along `+x`.
use super::*;

const ZEUS: Temple = Temple {
    floor: [68.3, 30.4],
    columns: [17, 8],
    radius: 0.95,
    height: 8.9,
    order: Order::Doric,
    steps: (3, 0.42),
    walls: ([-23.6, 23.6], 7.9, 1.2),
    porches: [5.6, 6.4],
    entablature: 3.1,
    rise: 4.1,
    tile: super::super::greek::MARBLE_TILE,
};
const STONE: Colour = [206, 178, 130];
const GREEN: Colour = [168, 178, 158];

pub(super) fn temple(s: &mut Site) {
    let ring: Vec<usize> = (0..ZEUS.ring().len()).collect();
    match s.phase {
        Some("temple") => {
            let dress = super::super::greek::temple::PLAIN;
            ZEUS.whole(s, &dress);
        }
        Some("cella") => {
            // The rebels of 115 brought down the ring; only the room was put up again.
            let fallen: Vec<_> = ring.iter().copied().filter(|i| i % 3 == 0).collect();
            ruin(s, &[], 0.05, 0., &flanks(&fallen));
            ZEUS.walls(s, true);
            inside(s, true);
            let [back, front] = ZEUS.walls.0;
            let (x, l) = (0.5 * (back + front), front - back);
            let eaves = ZEUS.eaves_m() - 0.14 * ZEUS.entablature;
            s.with_finish(Finish::RoofTile, |s| {
                s.gable(CLAY_TILE, [x, 0., l + 0.8, 18.4], eaves, 3.2);
            });
            block_top(s, eaves);
        }
        Some("ruin") => {
            let fallen: Vec<_> = ring.iter().copied().filter(|i| i % 2 == 1).collect();
            ruin(s, &[], 0.06, 1.8, &flanks(&fallen));
            let n = s.steps(120, 50, 16);
            s.strewn(STONE, [0., 0., 74., 38.], 0., n, 1.8);
            // One corner of the room stood highest.
            s.block(STONE, [-20., -7.9, 4., 1.2], 1.26, 5.6);
        }
        Some("rising") => {
            let up: Vec<_> = ring
                .iter()
                .copied()
                .filter(|i| (22..38).contains(i))
                .collect();
            ruin(s, &up, 0.06, 3.4, &[9, 11, 13, 15, 17, 19]);
            inside(s, false);
        }
        _ => {
            // All but a few of the ring's columns stand again, most without their beams.
            let up: Vec<_> = ring
                .iter()
                .copied()
                .filter(|i| ![4, 5, 12, 13, 41, 42].contains(i))
                .collect();
            ruin(s, &up, 0.3, 4.2, &[]);
            inside(s, false);
        }
    }
}

fn ruin(s: &mut Site, whole: &[usize], stumps: f32, walls: f32, fallen: &[usize]) {
    let left = Ruin {
        whole,
        broken: &[],
        stumps,
        beams: s.phase == Some("now"),
        walls,
        fallen,
    };
    ZEUS.ruin(s, &left);
}

/// Only the columns of the long sides, which fell outward.
fn flanks(all: &[usize]) -> Vec<usize> {
    let long = |i: &&usize| (8..23).contains(*i) || (31..46).contains(*i);
    all.iter().filter(long).copied().collect()
}

/// The room's roof is ceiled at the wall's head.
fn block_top(s: &mut Site, y: f32) {
    let [back, front] = ZEUS.walls.0;
    s.block(
        STONE,
        [0.5 * (back + front), 0., front - back, 17.],
        y - 0.3,
        y,
    );
}

/// Ten columns of green marble along each side of the room, and the god on his great throne.
fn inside(s: &mut Site, whole: bool) {
    let lo = ZEUS.floor_m();
    for side in [-1., 1.] {
        for i in 0..10 {
            let p = Vec2::new(-12. + 2.9 * i as f32, side * 6.4);
            if whole {
                s.smooth_column(GREEN, p, lo, [0.4, 7.]);
            } else {
                s.stump(GREEN, p, lo, [0.4, 7.], 0.5 * spread(i + 5));
            }
        }
    }
    s.block(STONE, [-12.6, 0., 8., 10.], lo, lo + 1.6);
    if whole {
        // Seated, as at Olympia, whose statue this one copied.
        s.block(MARBLE, [-13.6, 0., 3.2, 4.], lo + 1.6, lo + 5.2);
        s.roundel(
            MARBLE,
            [-13.2, 0.],
            &[
                (1.3, lo + 4.4),
                (1.5, lo + 6.6),
                (0.5, lo + 7.4),
                (0.75, lo + 8.1),
                (0., lo + 8.9),
            ],
        );
    }
}
