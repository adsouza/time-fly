//! The museum's military helicopters, one table each: published lengths, rotors and heights, with
//! the sections between them read off photographs.
use super::{Airframe, CANOPY, Egg, Facing, Gear, Ink, PIPE, Rotor, Screw, fin, pod, pods, wing};
use Ink::{Nose, Skin, Trim};

/// Bell UH-1A Iroquois, the first Huey.
pub(crate) const HUEY: Airframe = Airframe {
    body: &[
        (Skin, &[[-6.4, 2.3, 0.2, 0.14], [-4.4, 2.15, 0.26, 0.2]]),
        (Trim, &[[-4.4, 2.15, 0.27, 0.21], [-3.6, 2.1, 0.29, 0.23]]),
        (
            Skin,
            &[
                [-3.6, 2.1, 0.28, 0.22],
                [-1.4, 1.9, 0.35, 0.3],
                [-0.2, 1.55, 0.85, 0.9],
                [2.8, 1.45, 0.9, 1.2],
                [4.2, 1.3, 0.8, 1.05],
            ],
        ),
        (
            Nose,
            &[
                [4.2, 1.3, 0.8, 1.05],
                [5.2, 1.1, 0.55, 0.75],
                [5.7, 1., 0.12, 0.2],
            ],
        ),
    ],
    panels: &[
        wing(Skin, [-3.8, -4.6, 2.1, 0.15], [-3.9, -4.5, 2.1, 1.35], 0.08),
        fin(Trim, [-5.6, -6.6, 2.4], [-6.5, -7.1, 4.], 0.14),
    ],
    pods: &[pod(PIPE, [-1.3, 2.6, 0.], [-1.9, 2.7, 0.], [0.22, 0.24])],
    eggs: &[
        Egg(Skin, [0.6, 2.6, 0.], [2., 0.55, 0.62]),
        Egg(CANOPY, [4.2, 1.7, 0.], [1.05, 0.6, 1.]),
    ],
    panes: &[(CANOPY, [1.9, 1.75, 0.75, 0.35, 1.22])],
    rotors: &[Rotor {
        hub: [1.1, 3.75, 0.],
        shaft: 0.9,
        blades: &[[8., 6.7, 0.35], [188., 6.7, 0.35]],
        chord: 0.38,
        tips: Trim,
    }],
    screws: &[Screw {
        hub: [-6.7, 3.7, 0.25],
        radius: 1.3,
        blades: 2,
        facing: Facing::Side,
    }],
    gear: Gear::Skids([-1., 3.6, 1.15, 0.8]),
};

/// Bell AH-1J SeaCobra: a gunship barely a metre wide.
pub(crate) const COBRA: Airframe = Airframe {
    body: &[
        (
            Skin,
            &[
                [-7., 2.3, 0.2, 0.14],
                [-1.6, 1.95, 0.4, 0.35],
                [0., 1.75, 0.8, 0.48],
                [3.6, 1.6, 0.75, 0.48],
            ],
        ),
        (
            Nose,
            &[
                [3.6, 1.6, 0.75, 0.48],
                [5.6, 1.35, 0.45, 0.4],
                [6.6, 1.25, 0.08, 0.08],
            ],
        ),
    ],
    panels: &[
        wing(Skin, [0.4, -0.5, 1.5, 0.45], [0.2, -0.5, 1.45, 1.65], 0.14),
        wing(Skin, [-4.2, -5., 2.2, 0.15], [-4.3, -4.9, 2.2, 1.1], 0.08),
        fin(Skin, [-5.9, -7.1, 2.4], [-7., -7.7, 4.1], 0.14),
    ],
    pods: &[
        pods(Skin, [1., 2.75, 0.45], [-2., 2.75, 0.4], [0.38, 0.3]),
        pods(PIPE, [-2., 2.75, 0.4], [-2.4, 2.8, 0.4], [0.24, 0.24]),
        pods(Skin, [0.9, 1.15, 1.45], [-0.7, 1.15, 1.45], [0.2, 0.2]),
        pod(PIPE, [5.7, 0.9, 0.], [6.7, 0.8, 0.], [0.07, 0.05]),
    ],
    eggs: &[
        Egg(CANOPY, [3.2, 2.3, 0.], [2.3, 0.5, 0.42]),
        Egg(Skin, [5.4, 0.85, 0.], [0.4, 0.28, 0.3]),
    ],
    panes: &[],
    rotors: &[Rotor {
        hub: [0.4, 3.9, 0.],
        shaft: 1.,
        blades: &[[10., 6.7, 0.35], [190., 6.7, 0.35]],
        chord: 0.6,
        tips: Trim,
    }],
    screws: &[Screw {
        hub: [-7.3, 3.8, 0.25],
        radius: 1.3,
        blades: 2,
        facing: Facing::Side,
    }],
    gear: Gear::Skids([-1.2, 3.2, 1.05, 1.]),
};

/// Sikorsky H-19, flown by the Navy as the HO4S: its engine in the nose under the cockpit.
pub(crate) const CHICKASAW: Airframe = Airframe {
    body: &[
        (Skin, &[[-7.04, 2.75, 0.2, 0.16], [-5.06, 2.65, 0.3, 0.24]]),
        (Trim, &[[-5.06, 2.65, 0.31, 0.25], [-3.96, 2.6, 0.38, 0.3]]),
        (
            Skin,
            &[
                [-3.96, 2.6, 0.37, 0.29],
                [-1.76, 2.3, 0.75, 0.6],
                [-1.1, 1.75, 1.25, 0.85],
                [2.86, 1.75, 1.35, 0.87],
            ],
        ),
        (
            Nose,
            &[
                [2.86, 1.75, 1.35, 0.87],
                [4.4, 1.5, 1.05, 0.8],
                [5.17, 1.35, 0.5, 0.45],
            ],
        ),
    ],
    panels: &[
        wing(Skin, [-5.7, -6.5, 2.9, 0.1], [-5.8, -6.5, 2.7, 1.1], 0.08),
        fin(Skin, [-6.05, -7.05, 2.8], [-7.05, -7.6, 4.], 0.14),
    ],
    pods: &[],
    eggs: &[
        Egg(CANOPY, [2.85, 3.1, 0.], [1.2, 0.6, 0.82]),
        Egg(Skin, [0.2, 3.2, 0.], [2.4, 0.55, 0.6]),
    ],
    panes: &[(CANOPY, [0.4, 2.1, 0.9, 0.25, 0.87])],
    rotors: &[Rotor {
        hub: [0.55, 4.3, 0.],
        shaft: 0.7,
        blades: &[[171., 8.1, 0.7], [180., 8.1, 0.55], [189., 8.1, 0.7]],
        chord: 0.42,
        tips: Trim,
    }],
    screws: &[Screw {
        hub: [-7.15, 3.9, 0.3],
        radius: 1.35,
        blades: 2,
        facing: Facing::Side,
    }],
    gear: Gear::Wheels(&[[3.52, 0.7, 0.3, 1.], [-0.44, 1.65, 0.35, 1.3]]),
};

/// Sikorsky HH-52A Seaguard, the Coast Guard's flying boat of a helicopter.
pub(crate) const SEAGUARD: Airframe = Airframe {
    body: &[
        (Skin, &[[-6.6, 3., 0.22, 0.16], [-4.6, 2.8, 0.36, 0.28]]),
        (Trim, &[[-4.6, 2.8, 0.37, 0.29], [-3.2, 2.6, 0.52, 0.42]]),
        (
            Skin,
            &[
                [-3.2, 2.6, 0.51, 0.41],
                [-2., 2.2, 0.85, 0.65],
                [-0.5, 1.75, 1.3, 0.95],
                [1.6, 1.75, 1.3, 0.95],
            ],
        ),
        (Trim, &[[1.6, 1.75, 1.31, 0.96], [2.6, 1.75, 1.31, 0.96]]),
        (Skin, &[[2.6, 1.75, 1.3, 0.95], [3.2, 1.75, 1.3, 0.95]]),
        (
            Nose,
            &[
                [3.2, 1.75, 1.3, 0.95],
                [5., 1.6, 1., 0.85],
                [6.1, 1.35, 0.35, 0.35],
            ],
        ),
    ],
    panels: &[
        wing(Skin, [0.2, -0.6, 1.2, 0.9], [0.1, -0.5, 1.05, 1.7], 0.14),
        wing(Skin, [-5.4, -6.2, 3.3, 0.1], [-5.6, -6.2, 3.3, 1.5], 0.1),
        fin(Trim, [-5.4, -6.6, 3.1], [-6.6, -7.2, 4.7], 0.16),
    ],
    pods: &[pods(Skin, [0.9, 1., 1.85], [-1.4, 1., 1.85], [0.42, 0.28])],
    eggs: &[
        Egg(CANOPY, [4.1, 2.5, 0.], [1.3, 0.55, 0.86]),
        Egg(Skin, [1., 3.3, 0.], [2.3, 0.5, 0.7]),
    ],
    panes: &[(CANOPY, [-0.1, 2.15, 0.5, 0.22, 0.96])],
    rotors: &[Rotor {
        hub: [1.1, 4.35, 0.],
        shaft: 0.8,
        blades: &[[171., 8.1, 0.7], [180., 8.1, 0.55], [189., 8.1, 0.7]],
        chord: 0.42,
        tips: Trim,
    }],
    screws: &[Screw {
        hub: [-6.9, 4.5, 0.3],
        radius: 1.35,
        blades: 2,
        facing: Facing::Side,
    }],
    gear: Gear::Wheels(&[[-0.2, 1.85, 0.4, 1.], [-5.6, 0., 0.22, 2.8]]),
};

/// Piasecki H-21 Shawnee, the bent "Flying Banana" with a rotor at each end.
pub(crate) const SHAWNEE: Airframe = Airframe {
    body: &[
        (
            Skin,
            &[
                [-7.6, 4.1, 0.5, 0.4],
                [-5.5, 3.7, 0.9, 0.7],
                [-2.5, 2.6, 1., 0.85],
                [0., 1.95, 1., 0.9],
                [4., 1.8, 1.05, 0.9],
                [6.2, 1.9, 1., 0.85],
            ],
        ),
        (
            CANOPY,
            &[
                [6.2, 1.9, 0.98, 0.84],
                [7.4, 1.75, 0.65, 0.6],
                [7.9, 1.6, 0.15, 0.15],
            ],
        ),
    ],
    panels: &[
        wing(Skin, [-6.4, -7.4, 3.6, 0.5], [-6.5, -7.3, 3.9, 2.1], 0.12),
        wing(Skin, [-6.2, -7.5, 3.1, 2.1], [-6.3, -7.5, 4.6, 2.1], 0.1),
    ],
    pods: &[],
    eggs: &[
        Egg(Skin, [5.3, 3.2, 0.], [1.2, 0.8, 0.5]),
        Egg(Skin, [-6.9, 4.7, 0.], [1.1, 0.7, 0.5]),
    ],
    panes: &[(CANOPY, [1.4, 2.2, 2.2, 0.2, 0.91])],
    rotors: &[
        Rotor {
            hub: [5.3, 4.2, 0.],
            shaft: 0.4,
            blades: &[[40., 6.7, 0.45], [160., 6.7, 0.45], [280., 6.7, 0.45]],
            chord: 0.46,
            tips: Trim,
        },
        Rotor {
            hub: [-6.9, 5.6, 0.],
            shaft: 0.4,
            blades: &[[100., 6.7, 0.45], [220., 6.7, 0.45], [340., 6.7, 0.45]],
            chord: 0.46,
            tips: Trim,
        },
    ],
    screws: &[],
    gear: Gear::Wheels(&[[5.4, 0., 0.3, 1.], [-2., 1.7, 0.4, 1.9]]),
};

/// Sikorsky UH-34D Seahorse of the Marines.
pub(crate) const SEAHORSE: Airframe = Airframe {
    body: &[
        (
            Skin,
            &[
                [-6.9, 2.6, 0.25, 0.18],
                [-2., 2.2, 0.9, 0.65],
                [0., 1.95, 1.2, 0.85],
                [2.6, 1.95, 1.25, 0.87],
            ],
        ),
        (
            Nose,
            &[
                [2.6, 1.95, 1.25, 0.87],
                [4.4, 1.75, 1.1, 0.8],
                [5.4, 1.4, 0.6, 0.5],
                [5.8, 1.2, 0.15, 0.15],
            ],
        ),
    ],
    panels: &[
        wing(Skin, [-5., -5.8, 2.9, 0.1], [-5.2, -5.8, 2.9, 1.4], 0.1),
        fin(Skin, [-5.4, -6.8, 2.8], [-6.9, -7.5, 4.7], 0.16),
    ],
    pods: &[],
    eggs: &[
        Egg(CANOPY, [2.7, 3.35, 0.], [1.15, 0.6, 0.82]),
        Egg(Skin, [0.3, 3.4, 0.], [2.2, 0.55, 0.6]),
    ],
    panes: &[(CANOPY, [0.2, 2.35, 0.9, 0.25, 0.86])],
    rotors: &[Rotor {
        hub: [0.6, 4.7, 0.],
        shaft: 0.8,
        blades: &[
            [167., 8.5, 0.8],
            [176., 8.5, 0.6],
            [184., 8.5, 0.6],
            [193., 8.5, 0.8],
        ],
        chord: 0.42,
        tips: Trim,
    }],
    screws: &[Screw {
        hub: [-7., 4.4, 0.3],
        radius: 1.45,
        blades: 4,
        facing: Facing::Side,
    }],
    gear: Gear::Wheels(&[[2.2, 1.85, 0.35, 1.4], [-5.6, 0., 0.25, 2.4]]),
};
