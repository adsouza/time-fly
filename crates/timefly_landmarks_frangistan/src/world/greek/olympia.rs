//! Olympia: the temples of Zeus and Hera, and the round shrine of Philip's family.
use super::*;

pub(super) const ZEUS: Temple = Temple {
    floor: [64.12, 27.68],
    columns: [13, 6],
    radius: 1.12,
    height: 10.43,
    order: Order::Doric,
    steps: (3, 0.5),
    walls: ([-23.4, 23.4], 7.9, 1.4),
    porches: [5.6, 7.4],
    entablature: 4.1,
    rise: 3.6,
    tile: MARBLE_TILE,
};

pub(super) fn zeus(s: &mut Site) {
    match s.phase {
        Some("temple") => {
            ZEUS.whole(
                s,
                &Dress {
                    open: true,
                    gilt: true,
                    ..PLAIN
                },
            );
            inside(s);
        }
        Some("ruin") => ZEUS.ruin(s, &FELLED),
        // One column of the back stands again.
        _ => ZEUS.ruin(
            s,
            &Ruin {
                whole: &[21],
                ..FELLED
            },
        ),
    }
    // The ramp to the front.
    s.loft(
        if s.phase == Some("temple") {
            ASHLAR
        } else {
            RUBBLE
        },
        Vec3::new(35.2, 0., 0.),
        Vec3::new(33.9, ZEUS.floor_m() - 0.1, 0.),
        Vec2::new(5., 6.),
    );
}

/// The columns lie in rows of drums along both flanks.
const FELLED: Ruin = Ruin {
    whole: &[],
    broken: &[],
    stumps: 0.1,
    beams: false,
    walls: 1.3,
    fallen: &[6, 7, 9, 10, 12, 13, 15, 16, 24, 26, 29, 32],
};

/// The two rows of columns inside and the seated Zeus of gold and ivory at the far end, whose
/// head nearly touches the ceiling.
fn inside(s: &mut Site) {
    let lo = ZEUS.floor_m();
    for i in 0..7 {
        for z in [-3.9, 3.9] {
            let p = Vec2::new(-14.5 + 4.6 * i as f32, z);
            s.order_column(MARBLE, Order::Doric, p, lo, [0.72, 7.4], 1.);
            s.order_column(MARBLE, Order::Doric, p, lo + 7.4, [0.5, 5.6], 1.);
        }
    }
    if !s.near() {
        return;
    }
    let x = -13.4;
    let base = lo + 1.1;
    s.block(DARK, [x, 0., 7.6, 6.4], lo, base);
    // The throne, its back, and the god's robe over his knees.
    s.block(TIMBER, [x - 1.6, 0., 3.4, 5.2], base, base + 4.6);
    s.block(TIMBER, [x - 3.1, 0., 0.5, 5.2], base + 4.6, base + 10.6);
    for z in [-2.35, 2.35] {
        s.block(GILT, [x - 1.2, z, 2.8, 0.45], base + 4.6, base + 6.6);
    }
    let at = |f: f32, y: f32, z: f32| Vec3::new(x + f, base + y, z);
    for z in [-1., 1.] {
        s.loft(
            GILT,
            at(1.5, 0.5, z),
            at(1.1, 5.4, z * 0.9),
            Vec2::new(1.5, 1.5),
        );
        s.loft(
            GILT,
            at(1.1, 4.4, z * 0.9),
            at(-1.4, 5.9, z * 0.7),
            Vec2::new(1.7, 1.6),
        );
        s.rod(IVORY, at(-1.5, 9.1, z * 1.5), at(0.2, 7., z * 2.4), 0.52);
        s.rod(
            IVORY,
            at(0.2, 7., z * 2.4),
            at(1.6, 7.6 + 0.9 * z, z * 2.3),
            0.42,
        );
        s.block(IVORY, [x + 2., z, 1.6, 0.8], base, base + 0.6);
    }
    let body = [x - 1.5, 0.];
    s.roundel(
        IVORY,
        body,
        &[
            (1.35, base + 5.2),
            (1.25, base + 7.),
            (1.75, base + 9.),
            (0.6, base + 9.9),
            (0.55, base + 10.1),
        ],
    );
    let head = [x - 1.35, 0.];
    s.roundel(
        IVORY,
        head,
        &[
            (0.5, base + 9.9),
            (0.85, base + 10.6),
            (0.8, base + 11.3),
            (0.75, base + 11.4),
        ],
    );
    s.roundel(
        GILT,
        head,
        &[
            (0.92, base + 11.3),
            (0.92, base + 11.6),
            (0.5, base + 11.95),
        ],
    );
    // His sceptre, and the Victory on his right hand.
    s.rod(GILT, at(2.1, 0.1, -2.5), at(1.2, 10.8, -2.5), 0.16);
    s.roundel(
        GILT,
        [x + 1.9, 2.3],
        &[(0.35, base + 8.6), (0.28, base + 9.4), (0.05, base + 10.5)],
    );
}

const HERA: Temple = Temple {
    floor: [50.01, 18.75],
    columns: [16, 6],
    radius: 0.6,
    height: 5.22,
    order: Order::Doric,
    steps: (2, 0.42),
    walls: ([-20.3, 20.3], 5.3, 1.2),
    porches: [3.4, 4.4],
    entablature: 1.7,
    rise: 2.5,
    tile: CLAY_TILE,
};

pub(super) fn hera(s: &mut Site) {
    let low = Ruin {
        whole: &[],
        broken: &[],
        stumps: 0.16,
        beams: false,
        walls: 1.1,
        fallen: &[],
    };
    match s.phase {
        // Oak columns gave way to stone ones a few at a time.
        Some("timber") => HERA.whole(
            s,
            &Dress {
                columns: |i| if i % 3 == 1 { WORN } else { TIMBER },
                ..PLAIN
            },
        ),
        Some("stone") => HERA.whole(
            s,
            &Dress {
                columns: |i| if i == 23 { TIMBER } else { WORN },
                ..PLAIN
            },
        ),
        Some("ruin") => HERA.ruin(s, &low),
        _ => HERA.ruin(
            s,
            &Ruin {
                whole: &[33, 34, 35],
                broken: &[(5, 0.75), (30, 0.6)],
                beams: true,
                ..low
            },
        ),
    }
}

const PHILIPPEION: Tholos = Tholos {
    floor: 6.95,
    steps: (3, 0.32),
    columns: 18,
    column: [0.31, 6.1],
    order: Order::Ionic,
    wall: [4.15, 0.55],
    entablature: 1.3,
    rise: 2.4,
    tile: MARBLE_TILE,
    finial: BRONZE,
};

pub(super) fn philippeion(s: &mut Site) {
    match s.phase {
        Some("tholos") => PHILIPPEION.whole(s),
        Some("ruin") => PHILIPPEION.ruin(s, [0, 0], 0.05, 0.4),
        _ => PHILIPPEION.ruin(s, [9, 3], 0.05, 0.5),
    }
}
