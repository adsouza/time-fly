//! The horse buses: the knifeboard bus of the 1850s and the garden seat bus of the 1880s, without
//! their horses ([`beasts`]).
use super::wheels::{Body, Rim, back_axle};
use super::*;

pub const KNIFEBOARD: Body = Body {
    top: 3.02,
    side: 1.0,
    front: 0.5,
    back: -3.0,
    wheels: [0.44, 0.58],
    apart: 0.93,
    rim: Rim::Spoked(Paint::Livery, 10),
    seat: [0.12, 2.56, 0.0],
};
pub const GARDEN_SEAT: Body = Body {
    top: 3.4,
    side: 1.15,
    front: 0.82,
    back: -2.7,
    wheels: [0.46, 0.62],
    apart: 1.02,
    // The General had them all yellow by the end of the century.
    rim: Rim::Spoked(Paint::Fixed(YELLOW), 10),
    seat: [0.35, 2.72, 0.0],
};

/// How high (m) a horse bus's line's name stands, and how far out, and the same for its
/// destination.
pub(super) fn boards(kind: Kind) -> [(f32, f32); 2] {
    match kind {
        Kind::Knifeboard => [(1.19, 0.915), (2.05, 0.93)],
        _ => [(1.28, 0.975), (2.68, 1.135)],
    }
}

/// The colours of the lines in [`routes`]' order. The Royal Blues, and the red Favorite, are in
/// Moore's "Omnibuses and Cabs" (1902); the others are from the colours he lists.
const LIVERIES: [[u8; 3]; 5] = [
    [34, 58, 118],
    [150, 34, 30],
    [44, 88, 54],
    [88, 54, 36],
    [196, 158, 58],
];

pub(super) fn livery(route: usize) -> [u8; 3] {
    LIVERIES[route % LIVERIES.len()]
}

/// The saloon: panels that lean out from the floor, windows, and a cornice.
pub(super) fn saloon(shapes: &mut Shapes, [front, back]: [f32; 2], side: f32, ys: [f32; 5]) {
    let [floor, waist, sill, head, roof] = ys;
    let b = -back;
    let paint = shapes.of(Paint::Livery);
    hull(
        paint,
        &[
            level(floor, front - 0.1, b, side - 0.2, 0.03),
            level(waist, front, b, side - 0.04, 0.03),
            level(sill, front, b, side, 0.03),
        ],
    );
    hull(
        paint,
        &[
            level(head, front, b, side, 0.03),
            level(roof, front, b, side, 0.03),
        ],
    );
    hull(
        shapes.fixed(GLASS),
        &[
            level(sill, front - 0.02, b - 0.02, side - 0.03, 0.03),
            level(head, front - 0.02, b - 0.02, side - 0.03, 0.03),
        ],
    );
    let (y, high) = ((sill + head) / 2.0, head - sill);
    for k in 0..=5 {
        let x = (back + 0.05).lerp(front - 0.05, k as f32 / 5.0);
        for z in [-side + 0.02, side - 0.02] {
            block(shapes.fixed(CREAM), [x, y, z], [0.08, high, 0.05]);
        }
    }
    for z in [-side + 0.05, 0.0, side - 0.05] {
        block(
            shapes.fixed(CREAM),
            [front - 0.02, y, z],
            [0.05, high, 0.08],
        );
    }
    // The door at the back.
    let black = shapes.fixed(BLACK);
    span(
        black,
        [back - 0.015, floor + 0.05, -0.34],
        [back, head, 0.34],
    );
}

/// The driver's bench and footboard, up at the roof's front, and the lamp below.
fn box_seat(shapes: &mut Shapes, front: f32, deck: f32) {
    let wood = shapes.fixed(WOOD);
    block(wood, [front - 0.3, deck + 0.42, 0.0], [0.42, 0.07, 1.0]);
    block(wood, [front - 0.52, deck + 0.66, 0.0], [0.06, 0.42, 1.0]);
    let paint = shapes.of(Paint::Livery);
    block(paint, [front - 0.3, deck + 0.2, 0.0], [0.36, 0.38, 0.9]);
    block(paint, [front, deck - 0.06, 0.0], [0.26, 0.05, 1.1]);
    block(paint, [front + 0.12, deck + 0.04, 0.0], [0.04, 0.24, 1.1]);
    for z in [-0.62, 0.62] {
        block(
            shapes.fixed(GREY),
            [front + 0.03, deck - 0.5, z],
            [0.12, 0.2, 0.12],
        );
    }
}

/// The back axle and its springs.
fn running_gear(shapes: &mut Shapes, kind: Kind, body: &Body, floor: f32) {
    let axle = back_axle(kind, body);
    let ends = [-1.0, 1.0].map(|s| axle + Vec3::Z * (s * body.apart));
    let black = shapes.fixed(BLACK);
    taper(black, ends[0], ends[1], 0.035, 0.035);
    for z in [-0.6, 0.6] {
        let (y, high) = ((axle.y + floor) / 2.0, floor - axle.y);
        block(black, [axle.x, y, z], [0.8, 0.05, 0.06]);
        block(black, [axle.x, y, z], [0.1, high, 0.06]);
    }
}

/// The middle of the knifeboard's seats along it and how long they are, and how high.
pub(super) fn knifeboard_seats() -> ([f32; 2], f32) {
    let (front, back) = (KNIFEBOARD.front - 0.85, KNIFEBOARD.back);
    ([(front + back) / 2.0, front - back - 0.2], 2.615)
}

/// The garden seat bus's roof, and its benches: how many, and where each is along it.
pub(super) const GARDEN_DECK_M: f32 = 2.36;
pub(super) const GARDEN_ROWS: usize = 5;
pub(super) fn garden_row(row: usize) -> f32 {
    GARDEN_SEAT.back + 0.25 + 0.62 * row as f32
}

/// Seats back to back along the roof's middle, reached by iron rungs beside the door.
pub(super) fn knifeboard(shapes: &mut Shapes) {
    let body = &KNIFEBOARD;
    let (front, back, side) = (body.front - 0.25, body.back, 0.92);
    let floor = 0.72;
    saloon(shapes, [front, back], side, [floor, 1.05, 1.32, 1.9, 2.16]);
    hull(
        shapes.fixed(CREAM),
        &[
            level(2.16, front + 0.12, -back + 0.06, side + 0.07, 0.06),
            level(2.21, front + 0.12, -back + 0.06, side + 0.07, 0.06),
            level(2.3, front, -back - 0.04, 0.45, 0.06),
        ],
    );
    let ([middle, long], top) = knifeboard_seats();
    let wood = shapes.fixed(WOOD);
    block(wood, [middle, 2.42, 0.0], [long, 0.3, 0.34]);
    block(wood, [middle, top - 0.025, 0.0], [long, 0.05, 0.86]);
    block(wood, [middle, 2.8, 0.0], [long, 0.44, 0.06]);
    box_seat(shapes, front + 0.2, 2.1);
    // The conductor's step, and the rungs up.
    let black = shapes.fixed(BLACK);
    block(black, [back - 0.17, 0.46, -0.1], [0.34, 0.05, 1.0]);
    for z in [-0.4, 0.2] {
        block(black, [back - 0.1, 0.6, z], [0.04, 0.3, 0.04]);
    }
    for k in 0..6 {
        let y = 0.9 + 0.26 * k as f32;
        block(black, [back - 0.09, y, 0.62], [0.03, 0.03, 0.34]);
        for z in [0.46, 0.78] {
            block(black, [back - 0.05, y, z], [0.1, 0.03, 0.03]);
        }
    }
    let rail = [
        Vec3::new(back - 0.1, 2.2, 0.46),
        Vec3::new(back - 0.1, body.top, 0.46),
    ];
    taper(black, rail[0], rail[1], 0.018, 0.018);
    running_gear(shapes, Kind::Knifeboard, body, floor);
}

/// Benches across the roof with an aisle between them, boards along its edge, and a stair up
/// from the platform at the back.
pub(super) fn garden_seat(shapes: &mut Shapes) {
    let body = &GARDEN_SEAT;
    let (front, back, side) = (body.front - 0.2, body.back, 0.98);
    let (floor, deck) = (0.78, GARDEN_DECK_M);
    saloon(
        shapes,
        [front, back],
        side,
        [floor, 1.12, 1.42, 2.02, deck - 0.06],
    );
    let end = -(Kind::GardenSeat.build().length_m as f32) / 2.0;
    let wood = shapes.fixed(WOOD);
    span(
        wood,
        [back + 0.02, deck - 0.06, -body.side + 0.05],
        [front + 0.14, deck, body.side - 0.05],
    );
    span(
        wood,
        [end + 0.35, deck - 0.06, -body.side + 0.05],
        [back + 0.02, deck, 0.2],
    );
    // The boards that carry the ends of the route.
    let z = body.side - 0.02;
    let boards = shapes.fixed(CREAM);
    for z in [-z, z] {
        span(
            boards,
            [back, deck + 0.06, z - 0.015],
            [front + 0.14, deck + 0.5, z + 0.015],
        );
    }
    span(
        boards,
        [end + 0.35, deck + 0.06, -z - 0.015],
        [back, deck + 0.5, -z + 0.015],
    );
    for row in 0..GARDEN_ROWS {
        let x = garden_row(row);
        for z in [-0.6, 0.6] {
            let wood = shapes.fixed(WOOD);
            for slat in 0..4 {
                let along = 0.1 * slat as f32;
                block(wood, [x + along, deck + 0.44, z], [0.07, 0.03, 0.8]);
                let (lean, up) = (0.025 * slat as f32, 0.13 * slat as f32);
                let y = deck + 0.6 + up;
                block(wood, [x - 0.1 - lean, y, z], [0.03, 0.08, 0.8]);
            }
            let black = shapes.fixed(BLACK);
            for side in [-0.34, 0.34] {
                block(black, [x + 0.12, deck + 0.22, z + side], [0.3, 0.44, 0.03]);
                let y = deck + 0.7;
                block(black, [x - 0.12, y, z + side], [0.03, 0.68, 0.03]);
            }
        }
    }
    // The rail round the seats, over the boards.
    let black = shapes.fixed(BLACK);
    let y = body.top - 0.43;
    for z in [-z, z] {
        let ends = [back, front + 0.1].map(|x| Vec3::new(x, y, z));
        taper(black, ends[0], ends[1], 0.018, 0.018);
        for k in 0..5 {
            let x = back.lerp(front + 0.1, k as f32 / 4.0);
            block(black, [x, deck + 0.3, z], [0.03, 0.6, 0.03]);
        }
    }
    box_seat(shapes, front + 0.06, deck - 0.1);
    let platform = shapes.fixed(WOOD);
    span(
        platform,
        [end + 0.08, 0.5, -0.95],
        [back + 0.05, 0.58, 0.95],
    );
    let step = shapes.fixed(BLACK);
    block(step, [end + 0.5, 0.34, -0.9], [0.5, 0.04, 0.24]);
    block(step, [end + 0.5, 0.44, -0.94], [0.04, 0.2, 0.04]);
    let round = Vec3::new(end + 0.98, 0.0, 0.0);
    ns::stair(shapes, Paint::Livery, (round, [0.4, 0.95]), [0.58, deck]);
    running_gear(shapes, Kind::GardenSeat, body, floor);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_has_a_colour() {
        assert_eq!(routes(Kind::Knifeboard).len(), LIVERIES.len());
    }
}
