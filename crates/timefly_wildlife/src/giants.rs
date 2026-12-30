//! The biggest land mammals of the emptier stops, each from the skeletons found of it: the knobbed
//! uintathere, the pantodonts and early elephants of 50 million years ago, the hornless giant
//! rhinoceros and the horned arsinoithere of 35, the trunked astrapotheres of South America, and
//! the shaggy cattle and rhinoceros of the cold steppes. `data/ecology/README.md` says where each
//! is known from and how big it was.

use super::*;
use coat::Skin;
use legs::{Make, Stand};
use limbs::Leg;
use timefly_core::fauna::cenozoic::Species;
use timefly_geom::{loft, section_through, tube};

/// How a four-legged giant is built (model m, which are its own metres).
struct Look {
    /// The body from its rump to its nose: how far ahead, how high, half as tall and half as
    /// broad.
    rings: &'static [[f32; 4]],
    /// Which ring the head and neck turn about, and how far down they nod to feed.
    neck: usize,
    nod: f32,
    stand: Stand,
    /// How long its tail is and how thick at its root.
    tail: [f32; 2],
    /// How far ahead and how high its eyes are, and how big.
    eye: [f32; 3],
    /// How far ahead and how high its ears grow, how long and how broad they are.
    ear: [f32; 4],
    /// How far its trunk, its tusks or its horns reach beyond its nose.
    beyond: f32,
    hide: [u8; 3],
    nail: [u8; 3],
    skin: Skin,
}

/// *Uintatherium*: as heavy as a rhinoceros, on an elephant's legs.
const UINTATHERE: Look = Look {
    rings: &[
        [-1.66, 1.08, 0.06, 0.06],
        [-1.54, 1.12, 0.32, 0.28],
        [-1.2, 1.15, 0.5, 0.46],
        [-0.65, 1.1, 0.56, 0.57],
        [0., 1.07, 0.58, 0.6],
        [0.5, 1.15, 0.57, 0.53],
        [0.86, 1.22, 0.47, 0.41],
        [1.14, 1.24, 0.37, 0.3],
        [1.4, 1.23, 0.31, 0.245],
        [1.62, 1.2, 0.28, 0.22],
        [1.88, 1.12, 0.24, 0.195],
        [2.12, 1.04, 0.2, 0.165],
        [2.3, 0.98, 0.16, 0.14],
        [2.39, 0.95, 0.07, 0.08],
    ],
    neck: 7,
    nod: 0.34,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.68, 1.05],
        hip: [-1.1, 1.08],
        wide: 0.36,
        astride: 0.38,
        thick: 0.175,
    },
    tail: [0.72, 0.055],
    eye: [1.76, 1.2, 0.034],
    ear: [1.42, 1.44, 0.17, 0.06],
    beyond: 0.05,
    hide: [122, 108, 92],
    nail: [150, 138, 118],
    skin: Skin::Hide,
};

/// *Coryphodon*: a heavy wader with a big head, short tusks and five stout toes to a foot.
const CORYPHODON: Look = Look {
    rings: &[
        [-1.18, 0.7, 0.05, 0.05],
        [-1.09, 0.73, 0.21, 0.19],
        [-0.85, 0.76, 0.34, 0.33],
        [-0.42, 0.72, 0.38, 0.41],
        [0.05, 0.7, 0.39, 0.43],
        [0.42, 0.74, 0.37, 0.37],
        [0.68, 0.77, 0.31, 0.29],
        [0.88, 0.77, 0.25, 0.235],
        [1.05, 0.74, 0.225, 0.22],
        [1.23, 0.69, 0.19, 0.205],
        [1.4, 0.64, 0.155, 0.19],
        [1.55, 0.6, 0.12, 0.175],
        [1.62, 0.58, 0.05, 0.1],
    ],
    neck: 6,
    nod: 0.3,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.5, 0.67],
        hip: [-0.78, 0.7],
        wide: 0.25,
        astride: 0.28,
        thick: 0.118,
    },
    tail: [0.5, 0.045],
    eye: [1.2, 0.785, 0.024],
    ear: [1., 0.93, 0.1, 0.045],
    beyond: 0.03,
    hide: [104, 86, 72],
    nail: [142, 128, 108],
    skin: Skin::Hide,
};

/// *Numidotherium*: an early elephant no taller than a tapir, its brow high and its trunk short.
const NUMIDOTHERE: Look = Look {
    rings: &[
        [-0.97, 0.7, 0.04, 0.04],
        [-0.89, 0.73, 0.19, 0.16],
        [-0.65, 0.76, 0.29, 0.26],
        [-0.25, 0.73, 0.32, 0.315],
        [0.15, 0.73, 0.32, 0.31],
        [0.44, 0.78, 0.29, 0.25],
        [0.64, 0.85, 0.235, 0.19],
        [0.79, 0.92, 0.22, 0.175],
        [0.94, 0.93, 0.22, 0.165],
        [1.08, 0.86, 0.185, 0.14],
        [1.21, 0.77, 0.125, 0.105],
        [1.28, 0.72, 0.06, 0.06],
    ],
    neck: 6,
    nod: 0.4,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.42, 0.7],
        hip: [-0.62, 0.71],
        wide: 0.18,
        astride: 0.19,
        thick: 0.088,
    },
    tail: [0.36, 0.028],
    eye: [1.03, 0.92, 0.021],
    ear: [0.84, 1.04, 0.13, 0.075],
    beyond: 0.14,
    hide: [126, 110, 98],
    nail: [158, 146, 126],
    skin: Skin::Hide,
};

/// *Carodnia*: as big as a tapir but heavier in the bone, with a long tail.
const CARODNIA: Look = Look {
    rings: &[
        [-1.12, 0.76, 0.06, 0.06],
        [-1.02, 0.79, 0.22, 0.18],
        [-0.75, 0.82, 0.34, 0.31],
        [-0.3, 0.78, 0.37, 0.38],
        [0.15, 0.77, 0.37, 0.37],
        [0.5, 0.82, 0.34, 0.31],
        [0.76, 0.88, 0.265, 0.22],
        [0.95, 0.92, 0.22, 0.175],
        [1.12, 0.91, 0.205, 0.165],
        [1.3, 0.85, 0.17, 0.135],
        [1.46, 0.78, 0.125, 0.105],
        [1.57, 0.73, 0.05, 0.06],
    ],
    neck: 6,
    nod: 0.42,
    stand: Stand {
        make: Make::Soles,
        shoulder: [0.47, 0.76],
        hip: [-0.74, 0.78],
        wide: 0.21,
        astride: 0.22,
        thick: 0.098,
    },
    tail: [0.86, 0.075],
    eye: [1.23, 0.93, 0.023],
    ear: [1.01, 1.07, 0.12, 0.05],
    beyond: 0.02,
    hide: [112, 88, 66],
    nail: [84, 70, 56],
    skin: Skin::Fur,
};

/// *Notiolofos*: Antarctica's largest browser, a hoofed animal as heavy as a small horse.
const NOTIOLOFOS: Look = Look {
    rings: &[
        [-0.99, 1.06, 0.05, 0.05],
        [-0.91, 1.1, 0.19, 0.16],
        [-0.65, 1.12, 0.29, 0.26],
        [-0.2, 1.06, 0.32, 0.3],
        [0.25, 1.05, 0.33, 0.285],
        [0.55, 1.13, 0.3, 0.225],
        [0.77, 1.27, 0.25, 0.165],
        [0.95, 1.42, 0.21, 0.13],
        [1.1, 1.54, 0.185, 0.115],
        [1.25, 1.58, 0.17, 0.112],
        [1.42, 1.52, 0.148, 0.1],
        [1.59, 1.42, 0.115, 0.085],
        [1.72, 1.34, 0.085, 0.078],
        [1.78, 1.31, 0.04, 0.045],
    ],
    neck: 6,
    nod: 0.75,
    stand: Stand {
        make: Make::Hooves,
        shoulder: [0.5, 1.02],
        hip: [-0.68, 1.07],
        wide: 0.16,
        astride: 0.16,
        thick: 0.054,
    },
    tail: [0.42, 0.045],
    eye: [1.33, 1.6, 0.022],
    ear: [1.13, 1.7, 0.16, 0.042],
    beyond: 0.02,
    hide: [120, 96, 74],
    nail: [52, 44, 38],
    skin: Skin::Shag,
};

/// *Urtinotherium*: a rhinoceros without a horn, on long legs and with a long neck, that browsed
/// the crowns of trees.
const GIANT_RHINO: Look = Look {
    rings: &[
        [-1.98, 2.42, 0.1, 0.1],
        [-1.82, 2.5, 0.48, 0.38],
        [-1.4, 2.6, 0.8, 0.67],
        [-0.7, 2.56, 0.94, 0.88],
        [0., 2.56, 0.97, 0.9],
        [0.68, 2.72, 0.94, 0.76],
        [1.12, 2.92, 0.82, 0.57],
        [1.48, 3.18, 0.65, 0.42],
        [1.88, 3.54, 0.5, 0.33],
        [2.26, 3.88, 0.41, 0.28],
        [2.6, 4.1, 0.37, 0.265],
        [2.92, 4.14, 0.35, 0.26],
        [3.22, 4.04, 0.31, 0.24],
        [3.52, 3.88, 0.26, 0.205],
        [3.76, 3.72, 0.2, 0.175],
        [3.88, 3.63, 0.09, 0.1],
    ],
    neck: 7,
    nod: 0.28,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.94, 2.5],
        hip: [-1.34, 2.46],
        wide: 0.48,
        astride: 0.5,
        thick: 0.245,
    },
    tail: [1.1, 0.085],
    eye: [3.08, 4.2, 0.045],
    ear: [2.64, 4.4, 0.3, 0.09],
    beyond: 0.04,
    hide: [136, 122, 106],
    nail: [164, 152, 132],
    skin: Skin::Hide,
};

/// *Embolotherium*: a brontothere with a bony ram on its nose, higher than its back.
const EMBOLOTHERE: Look = Look {
    rings: &[
        [-1.88, 1.52, 0.1, 0.1],
        [-1.72, 1.6, 0.44, 0.38],
        [-1.3, 1.68, 0.66, 0.62],
        [-0.6, 1.62, 0.72, 0.79],
        [0.08, 1.66, 0.76, 0.81],
        [0.58, 1.86, 0.8, 0.7],
        [0.94, 1.88, 0.67, 0.54],
        [1.24, 1.76, 0.48, 0.38],
        [1.54, 1.62, 0.36, 0.3],
        [1.84, 1.52, 0.31, 0.29],
        [2.14, 1.44, 0.28, 0.265],
        [2.4, 1.36, 0.23, 0.22],
        [2.54, 1.31, 0.1, 0.12],
    ],
    neck: 7,
    nod: 0.36,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.7, 1.58],
        hip: [-1.2, 1.6],
        wide: 0.48,
        astride: 0.5,
        thick: 0.225,
    },
    tail: [0.95, 0.07],
    eye: [2., 1.6, 0.04],
    ear: [1.56, 1.9, 0.21, 0.08],
    beyond: 0.22,
    hide: [112, 92, 76],
    nail: [140, 126, 106],
    skin: Skin::Hide,
};

/// *Arsinoitherium*: two hollow horns side by side over its nose, each as long as its skull is
/// high and more.
const ARSINOITHERE: Look = Look {
    rings: &[
        [-1.48, 1.04, 0.07, 0.07],
        [-1.35, 1.09, 0.32, 0.28],
        [-1., 1.14, 0.52, 0.48],
        [-0.4, 1.09, 0.56, 0.61],
        [0.15, 1.1, 0.58, 0.61],
        [0.55, 1.2, 0.55, 0.5],
        [0.85, 1.21, 0.44, 0.38],
        [1.08, 1.16, 0.34, 0.29],
        [1.32, 1.1, 0.285, 0.24],
        [1.56, 1.02, 0.26, 0.215],
        [1.8, 0.94, 0.21, 0.175],
        [2., 0.87, 0.155, 0.135],
        [2.1, 0.84, 0.06, 0.08],
    ],
    neck: 7,
    nod: 0.34,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.6, 1.06],
        hip: [-0.98, 1.08],
        wide: 0.36,
        astride: 0.39,
        thick: 0.18,
    },
    tail: [0.7, 0.05],
    eye: [1.5, 1.12, 0.032],
    ear: [1.18, 1.36, 0.17, 0.075],
    beyond: 0.2,
    hide: [134, 116, 98],
    nail: [156, 142, 120],
    skin: Skin::Hide,
};

/// *Palaeotherium magnum*: a cousin of the horses with a long neck and three toes to a foot.
const PALAEOTHERE: Look = Look {
    rings: &[
        [-0.96, 0.91, 0.05, 0.05],
        [-0.88, 0.94, 0.19, 0.16],
        [-0.62, 0.98, 0.3, 0.27],
        [-0.15, 0.93, 0.33, 0.32],
        [0.28, 0.94, 0.33, 0.3],
        [0.56, 1.04, 0.29, 0.22],
        [0.77, 1.19, 0.23, 0.155],
        [0.95, 1.35, 0.19, 0.125],
        [1.1, 1.46, 0.17, 0.115],
        [1.26, 1.48, 0.16, 0.112],
        [1.43, 1.41, 0.138, 0.098],
        [1.58, 1.32, 0.105, 0.082],
        [1.7, 1.25, 0.075, 0.07],
        [1.76, 1.22, 0.035, 0.04],
    ],
    neck: 6,
    nod: 0.8,
    stand: Stand {
        make: Make::Hooves,
        shoulder: [0.5, 0.92],
        hip: [-0.66, 0.95],
        wide: 0.17,
        astride: 0.17,
        thick: 0.062,
    },
    tail: [0.46, 0.036],
    eye: [1.35, 1.49, 0.021],
    ear: [1.14, 1.59, 0.14, 0.045],
    beyond: 0.02,
    hide: [134, 100, 72],
    nail: [58, 48, 42],
    skin: Skin::Fur,
};

/// An astrapothere (*Parastrapotherium*, *Astrapotherium*): long and low, with a short trunk over
/// tusks that kept each other sharp.
const ASTRAPOTHERE: Look = Look {
    rings: &[
        [-1.72, 0.96, 0.07, 0.07],
        [-1.6, 1.01, 0.28, 0.24],
        [-1.2, 1.07, 0.44, 0.41],
        [-0.5, 1.03, 0.5, 0.54],
        [0.2, 1.05, 0.53, 0.54],
        [0.65, 1.16, 0.5, 0.44],
        [0.95, 1.22, 0.4, 0.33],
        [1.2, 1.27, 0.325, 0.255],
        [1.42, 1.3, 0.3, 0.235],
        [1.64, 1.27, 0.295, 0.23],
        [1.84, 1.15, 0.25, 0.2],
        [2., 1.02, 0.17, 0.155],
        [2.07, 0.97, 0.07, 0.08],
    ],
    neck: 7,
    nod: 0.32,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.68, 1.04],
        hip: [-1.14, 1.],
        wide: 0.32,
        astride: 0.34,
        thick: 0.145,
    },
    tail: [0.66, 0.05],
    eye: [1.68, 1.33, 0.031],
    ear: [1.34, 1.52, 0.2, 0.09],
    beyond: 0.24,
    hide: [118, 104, 96],
    nail: [150, 138, 120],
    skin: Skin::Hide,
};

/// *Gomphotherium*: an elephant with a long lower jaw and four tusks.
const GOMPHOTHERE: Look = Look {
    rings: &[
        [-1.78, 1.76, 0.1, 0.1],
        [-1.62, 1.82, 0.48, 0.4],
        [-1.2, 1.87, 0.76, 0.66],
        [-0.5, 1.8, 0.86, 0.87],
        [0.2, 1.8, 0.88, 0.87],
        [0.75, 1.96, 0.83, 0.72],
        [1.08, 2.06, 0.68, 0.55],
        [1.34, 2.14, 0.53, 0.44],
        [1.6, 2.2, 0.48, 0.41],
        [1.86, 2.17, 0.45, 0.39],
        [2.12, 2.02, 0.37, 0.32],
        [2.36, 1.84, 0.25, 0.22],
        [2.48, 1.76, 0.1, 0.11],
    ],
    neck: 7,
    nod: 0.,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.76, 1.78],
        hip: [-1.14, 1.76],
        wide: 0.47,
        astride: 0.49,
        thick: 0.25,
    },
    tail: [1.05, 0.06],
    eye: [2.02, 2.16, 0.042],
    ear: [1.58, 2.34, 0.5, 0.36],
    beyond: 1.,
    hide: [134, 116, 98],
    nail: [172, 160, 138],
    skin: Skin::Hide,
};

/// *Elasmotherium*: a rhinoceros of the steppe as heavy as an elephant cow, with a hump and a
/// low pad of horn on its brow.
const ELASMOTHERE: Look = Look {
    rings: &[
        [-1.92, 1.36, 0.1, 0.1],
        [-1.76, 1.43, 0.42, 0.35],
        [-1.35, 1.51, 0.65, 0.58],
        [-0.6, 1.46, 0.72, 0.76],
        [0.05, 1.52, 0.77, 0.77],
        [0.55, 1.72, 0.8, 0.66],
        [0.94, 1.66, 0.67, 0.51],
        [1.28, 1.46, 0.48, 0.38],
        [1.58, 1.27, 0.37, 0.3],
        [1.88, 1.08, 0.31, 0.26],
        [2.18, 0.9, 0.24, 0.21],
        [2.42, 0.77, 0.18, 0.18],
        [2.54, 0.71, 0.08, 0.1],
    ],
    neck: 7,
    nod: 0.22,
    stand: Stand {
        make: Make::Pillars,
        shoulder: [0.68, 1.42],
        hip: [-1.26, 1.44],
        wide: 0.42,
        astride: 0.44,
        thick: 0.19,
    },
    tail: [0.95, 0.07],
    eye: [1.94, 1.18, 0.034],
    ear: [1.46, 1.55, 0.26, 0.08],
    beyond: 0.08,
    hide: [112, 86, 64],
    nail: [92, 78, 64],
    skin: Skin::Shag,
};

/// The wild yak, a bull: high at the shoulders, its hair hanging below its belly.
const YAK: Look = Look {
    rings: &[
        [-1.3, 1.08, 0.07, 0.07],
        [-1.19, 1.14, 0.29, 0.23],
        [-0.85, 1.18, 0.4, 0.36],
        [-0.3, 1.13, 0.46, 0.45],
        [0.2, 1.19, 0.51, 0.45],
        [0.54, 1.35, 0.55, 0.4],
        [0.84, 1.33, 0.47, 0.32],
        [1.05, 1.23, 0.36, 0.25],
        [1.23, 1.14, 0.27, 0.2],
        [1.41, 1.04, 0.22, 0.17],
        [1.59, 0.92, 0.165, 0.135],
        [1.72, 0.84, 0.125, 0.12],
        [1.79, 0.8, 0.05, 0.06],
    ],
    neck: 7,
    nod: 0.42,
    stand: Stand {
        make: Make::Hooves,
        shoulder: [0.6, 1.08],
        hip: [-0.88, 1.12],
        wide: 0.2,
        astride: 0.21,
        thick: 0.078,
    },
    tail: [0.95, 0.085],
    eye: [1.4, 1.13, 0.024],
    ear: [1.2, 1.25, 0.15, 0.045],
    beyond: 0.02,
    hide: [96, 72, 56],
    nail: [40, 34, 30],
    skin: Skin::Shag,
};

/// The muskox: a hump, short legs, and a skirt of hair that all but hides them.
const MUSKOX: Look = Look {
    rings: &[
        [-1., 0.8, 0.06, 0.06],
        [-0.92, 0.85, 0.24, 0.2],
        [-0.65, 0.89, 0.34, 0.32],
        [-0.2, 0.86, 0.38, 0.38],
        [0.18, 0.89, 0.41, 0.38],
        [0.46, 0.97, 0.42, 0.34],
        [0.7, 0.96, 0.36, 0.28],
        [0.88, 0.9, 0.29, 0.225],
        [1.04, 0.84, 0.23, 0.185],
        [1.2, 0.75, 0.19, 0.155],
        [1.35, 0.65, 0.145, 0.13],
        [1.45, 0.58, 0.105, 0.11],
        [1.5, 0.55, 0.04, 0.05],
    ],
    neck: 7,
    nod: 0.34,
    stand: Stand {
        make: Make::Hooves,
        shoulder: [0.46, 0.8],
        hip: [-0.66, 0.84],
        wide: 0.17,
        astride: 0.18,
        thick: 0.07,
    },
    tail: [0.14, 0.04],
    eye: [1.2, 0.83, 0.02],
    ear: [1.0, 0.9, 0.1, 0.04],
    beyond: 0.02,
    hide: [110, 80, 58],
    nail: [44, 36, 30],
    skin: Skin::Shag,
};

fn look(s: Species) -> Option<&'static Look> {
    Some(match s {
        Species::Uintatherium => &UINTATHERE,
        Species::Coryphodon => &CORYPHODON,
        Species::Numidotherium => &NUMIDOTHERE,
        Species::Carodnia => &CARODNIA,
        Species::Notiolofos => &NOTIOLOFOS,
        Species::GiantRhino => &GIANT_RHINO,
        Species::Embolotherium => &EMBOLOTHERE,
        Species::Arsinoitherium => &ARSINOITHERE,
        Species::Palaeotherium => &PALAEOTHERE,
        Species::Astrapothere => &ASTRAPOTHERE,
        Species::Gomphotherium => &GOMPHOTHERE,
        Species::Elasmotherium => &ELASMOTHERE,
        Species::Yak => &YAK,
        Species::Muskox => &MUSKOX,
        _ => return None,
    })
}

/// Tail, nose, half-width and acceptable difference in ground height, for one of the giants.
pub fn footprint(s: Species) -> Option<(f32, f32, f32, f64)> {
    let look = look(s)?;
    let (rump, nose) = (look.rings[0], look.rings[look.rings.len() - 1]);
    let half = look.rings.iter().map(|r| r[3]).fold(0., f32::max);
    // A tail hangs down more than it sticks out.
    let tail = rump[0] - 0.3 * look.tail[0];
    let tolerance = 0.07 + 0.05 * f64::from(half);
    Some((tail, nose[0] + look.beyond, half + 0.12, tolerance))
}

pub fn skin(s: Species) -> Option<Skin> {
    look(s).map(|l| l.skin)
}

/// What a giant is put together from, by colour, all but its legs and its tail.
#[derive(Default)]
struct Parts {
    body: Builder,
    head: Builder,
    dark: Builder,
    ivory: Builder,
    /// The horn sheaths and hoof-grey knobs of its head.
    horn: Builder,
    /// Pale hair on its head and its back.
    pale: Builder,
    pale_back: Builder,
    /// A trunk that swings, from its root.
    trunk: Option<(Builder, Vec3)>,
}

impl Look {
    /// The skin of its head or its body at `x` and `y`, on the `side` (±1).
    fn cheek(&self, x: f32, y: f32, side: f32) -> Vec3 {
        let [_, mid, h, w] = section_through(self.rings, x);
        let up = ((y - mid) / h).clamp(-0.98, 0.98);
        Vec3::new(x, y, side * w * (1. - up * up).sqrt())
    }

    fn pivot(&self) -> Vec3 {
        let [x, y, ..] = self.rings[self.neck];
        Vec3::new(x, y, 0.)
    }

    /// The body, the neck and the head, in one smooth skin but for the joint the head turns
    /// about.
    fn flesh(&self, parts: &mut Parts) {
        const COLS: usize = 20;
        let [first, .., last] = self.rings else {
            return;
        };
        let step = (last[0] - first[0]) / 44.;
        let [x, y, h, w] = self.rings[self.neck];
        // Either side runs on inside the other, a little thinner, so that no gap opens when the
        // head goes down.
        let hull = |from: f32, to: f32| {
            let rows = ((to - from) / step).ceil() as usize;
            let rings: Vec<_> = (0..=rows)
                .map(|i| section_through(self.rings, from + (to - from) * i as f32 / rows as f32))
                .collect();
            rings
        };
        let under = |mut rings: Vec<[f32; 4]>, sign: f32| {
            for r in &mut rings {
                let inside = (sign * (r[0] - x) / h).max(0.);
                let k = 1. - 0.35 * inside * inside;
                r[2] *= k;
                r[3] *= k;
            }
            rings
        };
        let body = under(hull(first[0], x + 0.75 * h), 1.);
        loft(&mut parts.body, &body, step, COLS);
        let head = under(hull(x - 0.75 * h, last[0]), -1.);
        loft(&mut parts.head, &head, step, COLS);
        oval(
            &mut parts.body,
            Vec3::new(x, y, 0.),
            Vec3::new(0.6 * w, 0.85 * h, 0.85 * w),
        );
        self.face(parts, 0.028 * (last[0] - x));
    }

    fn face(&self, parts: &mut Parts, line: f32) {
        let end = self.rings.len() - 1;
        let [nx, ny, nh, nw] = self.rings[end - 1];
        for side in [-1., 1.] {
            let [x, y, r] = self.eye;
            let at = self.cheek(x, y, side);
            oval(&mut parts.dark, at, Vec3::splat(r));
            // The brow over it.
            oval(
                &mut parts.head,
                at + Vec3::new(-0.3 * r, 1.05 * r, -0.35 * r * side),
                Vec3::new(2.1, 0.75, 1.1) * r,
            );
            let nostril = self.cheek(nx + 0.02, ny + 0.25 * nh, side);
            oval(
                &mut parts.dark,
                nostril,
                Vec3::new(0.24 * nh, 0.17 * nh, 0.12 * nw),
            );
            // The mouth, a dark line from the lips back to the cheek.
            let gape = nx - 0.42 * (nx - self.rings[self.neck][0]);
            let lip = |x: f32| {
                let [_, y, h, _] = section_through(self.rings, x);
                self.cheek(x, y - 0.5 * h, side)
            };
            let path: Vec<Vec3> = (0..=4)
                .map(|i| lip(gape + (nx + 0.6 * (nw * 0.5) - gape) * i as f32 / 4.))
                .collect();
            for pair in path.windows(2) {
                parts.dark.prism(pair[0], pair[1], 0.3 * line);
            }
            self.ear(&mut parts.head, side);
        }
    }

    /// An ear that stands up and out, or hangs as an elephant's does if it is broad.
    fn ear(&self, b: &mut Builder, side: f32) {
        let [x, y, long, broad] = self.ear;
        let root = self.cheek(x, y, side);
        if broad > 0.3 {
            let middle = root + Vec3::new(-0.3 * broad, -0.32 * long, 0.12 * side);
            oval(b, middle, Vec3::new(broad, 0.8 * long, 0.07));
            return;
        }
        let tip = root + Vec3::new(-0.35, 0.72, 0.6 * side) * long;
        let mid = root.lerp(tip, 0.5);
        tube(
            b,
            &[(root, 0.6 * broad), (mid, broad), (tip, 0.25 * broad)],
            0.6,
        );
    }

    /// The tail from the rump, hanging.
    fn tail(&self) -> (Builder, Vec3) {
        let mut b = Builder::default();
        let [x, y, ..] = self.rings[1];
        let [long, r] = self.tail;
        let root = Vec3::new(x + 0.02, y + 0.5 * self.rings[1][2], 0.);
        let at = |back: f32, down: f32| root + Vec3::new(-back, -down, 0.) * long;
        let points = [at(0., 0.), at(0.26, 0.14), at(0.36, 0.5), at(0.34, 1.)];
        let thick = [1., 0.85, 0.65, 0.42];
        let path: Vec<_> = points.iter().zip(thick).map(|(p, k)| (*p, k * r)).collect();
        tube(&mut b, &path, 1.);
        (b, root)
    }

    /// Hair that hangs in folds from the flanks, from one end to the other, down to `low` above
    /// the ground.
    fn skirt(&self, b: &mut Builder, [from, to]: [f32; 2], low: f32) {
        const ALONG: usize = 72;
        const ROUND: usize = 16;
        for side in [-1., 1.] {
            let at = |around: f32, along: f32| {
                let x = from + (to - from) * along;
                let [_, y, h, w] = section_through(self.rings, x);
                // Shorter toward either end, its locks uneven.
                let end = (2. * along - 1.).powi(6);
                let lock = 0.035 * (along * 151.).sin() + 0.03 * (along * 67.).sin();
                let hem = low + lock + end * 0.45 * (y - low);
                let top = y + 0.3 * h;
                // Down the outside and up again within.
                let (down, out) = if around < 0.5 {
                    (2. * around, 1.)
                } else {
                    (2. - 2. * around, 0.)
                };
                let level = top + (hem - top) * down;
                let up = ((level - y) / h).max(0.);
                let flank = w * (1. - up * up).sqrt();
                let fold = 0.016 * down * (along * 109.).sin();
                let lean = 1.01 + 0.05 * (1. - (2. * down - 1.).powi(2)) - 0.12 * down * down;
                let z = if out > 0. {
                    flank * lean + fold
                } else {
                    flank * 0.8 * (1. - 0.12 * down * down)
                };
                Vec3::new(x - 0.03 * down, level, side * z)
            };
            b.sheet(ALONG, ROUND, |around, along| {
                at(if side > 0. { around } else { 1. - around }, along)
            });
        }
    }
}

/// A point on the smooth curve through `path` (Catmull and Rom), and the girth there.
fn through<const N: usize>(path: &[(Vec3, [f32; N])], t: f32) -> (Vec3, [f32; N]) {
    let last = path.len() - 1;
    let i = ((t * last as f32) as usize).min(last - 1);
    let k = t * last as f32 - i as f32;
    let (k2, k3) = (k * k, k * k * k);
    let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(last)].map(|i| path[i]);
    let weights = [
        -0.5 * (k3 - 2. * k2 + k),
        2. * k3 - 3. * k2 + 1. - 0.5 * (k3 - k2),
        3. * k2 - 2. * k3 + 0.5 * (k3 - 2. * k2 + k),
        0.5 * (k3 - k2),
    ];
    let mut at = Vec3::ZERO;
    let mut girth = [0f32; N];
    for ((p, r), w) in near.into_iter().zip(weights) {
        at += w * p;
        for (g, r) in girth.iter_mut().zip(r) {
            *g += w * r;
        }
    }
    (at, girth.map(|g| g.max(0.002)))
}

/// A smooth limb, horn or plate of bone along `path`: at each point, how thick it is fore and aft
/// and how broad across, both halved, and round at both ends.
pub(crate) fn sweep(b: &mut Builder, path: &[(Vec3, [f32; 2])]) {
    const COLS: usize = 12;
    let rows = 4 * (path.len() - 1);
    let spots: Vec<_> = (0..=rows)
        .map(|i| through(path, i as f32 / rows as f32))
        .collect();
    let mut fore = Vec3::X;
    let mut rings: Vec<[Vec3; COLS]> = Vec::with_capacity(rows + 1);
    for (i, &(at, [thick, broad])) in spots.iter().enumerate() {
        let way = spots[(i + 1).min(rows)].0 - spots[i.saturating_sub(1)].0;
        let way = way.normalize_or(Vec3::Y);
        fore = fore
            .reject_from_normalized(way)
            .normalize_or(way.any_orthonormal_vector());
        let aside = way.cross(fore);
        rings.push(std::array::from_fn(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / COLS as f32).sin_cos();
            at + fore * (thick * c) + aside * (broad * s)
        }));
    }
    b.sheet(rows, COLS, |around, along| {
        rings[(along * rows as f32).round() as usize]
            [(around * COLS as f32).round() as usize % COLS]
    });
    for (at, [thick, broad]) in [spots[0], spots[rows]] {
        oval(b, at, Vec3::new(thick, 0.5 * (thick + broad), broad));
    }
}

/// A tapering tusk or horn through `path`, `r` thick at its root.
fn spike(b: &mut Builder, path: &[Vec3], r: f32) {
    let last = (path.len() - 1) as f32;
    let points: Vec<_> = path
        .iter()
        .enumerate()
        .map(|(i, p)| (*p, [r * (1. - 0.88 * (i as f32 / last).powf(1.5)); 2]))
        .collect();
    sweep(b, &points);
}

/// What sets one giant apart from the rest: its knobs, horns, tusks, trunk and hair.
fn adorn(s: Species, look: &Look, parts: &mut Parts) {
    match s {
        Species::GiantRhino | Species::Notiolofos | Species::Palaeotherium => return,
        Species::Embolotherium => return ram(parts),
        Species::Gomphotherium => return four_tusks(look, parts),
        Species::Elasmotherium => return brow_horn(parts),
        Species::Yak | Species::Muskox => return shaggy(s, look, parts),
        _ => {}
    }
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        match s {
            Species::Uintatherium => {
                // Three pairs of blunt knobs under the skin: over the ears, over the tusks and on
                // the nose.
                for (root, tip, r) in [
                    (at(1.5, 1.38, 0.13), at(1.45, 1.62, 0.19), 0.105),
                    (at(1.93, 1.22, 0.1), at(1.95, 1.37, 0.14), 0.082),
                    (at(2.22, 1.07, 0.05), at(2.28, 1.15, 0.065), 0.05),
                ] {
                    let mid = root.lerp(tip, 0.55);
                    let knob = [(root, r), (mid, 0.86 * r), (tip, 1.12 * r)];
                    tube(&mut parts.head, &knob, 1.);
                }
                let sabre = [
                    at(1.99, 0.93, 0.135),
                    at(1.99, 0.77, 0.15),
                    at(1.94, 0.6, 0.145),
                ];
                spike(&mut parts.ivory, &sabre, 0.04);
                // The flange of the lower jaw that sheathes it.
                oval(
                    &mut parts.head,
                    at(1.9, 0.9, 0.1),
                    Vec3::new(0.15, 0.13, 0.05),
                );
            }
            Species::Coryphodon => {
                let tusk = [
                    at(1.42, 0.55, 0.16),
                    at(1.46, 0.47, 0.205),
                    at(1.47, 0.41, 0.225),
                ];
                spike(&mut parts.ivory, &tusk, 0.028);
            }
            Species::Numidotherium => {
                let tusk = [at(1.18, 0.7, 0.07), at(1.22, 0.62, 0.085)];
                spike(&mut parts.ivory, &tusk, 0.022);
            }
            Species::Carodnia => {
                let fang = [at(1.42, 0.69, 0.08), at(1.44, 0.61, 0.09)];
                spike(&mut parts.ivory, &fang, 0.02);
            }
            Species::Arsinoitherium => {
                sweep(
                    &mut parts.horn,
                    &[
                        (at(1.74, 1.02, 0.1), [0.2, 0.115]),
                        (at(1.86, 1.3, 0.14), [0.17, 0.11]),
                        (at(2.01, 1.56, 0.2), [0.115, 0.085]),
                        (at(2.17, 1.77, 0.26), [0.055, 0.045]),
                        (at(2.24, 1.85, 0.28), [0.02, 0.02]),
                    ],
                );
                // The two small ones behind, over the eyes.
                let knob = [at(1.42, 1.3, 0.13), at(1.42, 1.43, 0.17)];
                spike(&mut parts.horn, &knob, 0.055);
            }
            Species::Astrapothere => {
                let upper = [
                    at(1.86, 0.97, 0.15),
                    at(1.94, 0.79, 0.2),
                    at(1.98, 0.62, 0.21),
                ];
                spike(&mut parts.ivory, &upper, 0.045);
                let lower = [
                    at(1.93, 0.85, 0.11),
                    at(2.04, 0.83, 0.15),
                    at(2.12, 0.89, 0.17),
                ];
                spike(&mut parts.ivory, &lower, 0.036);
            }
            _ => {}
        }
    }
    match s {
        Species::Numidotherium => sweep(
            &mut parts.head,
            &[
                (Vec3::new(1.16, 0.82, 0.), [0.105, 0.105]),
                (Vec3::new(1.29, 0.7, 0.), [0.078, 0.078]),
                (Vec3::new(1.36, 0.56, 0.), [0.06, 0.06]),
                (Vec3::new(1.37, 0.46, 0.), [0.05, 0.05]),
            ],
        ),
        Species::Astrapothere => sweep(
            &mut parts.head,
            &[
                (Vec3::new(1.84, 1.15, 0.), [0.15, 0.16]),
                (Vec3::new(2.06, 1.07, 0.), [0.13, 0.13]),
                (Vec3::new(2.19, 0.88, 0.), [0.1, 0.1]),
                (Vec3::new(2.22, 0.7, 0.), [0.085, 0.085]),
            ],
        ),
        _ => {}
    }
}

/// The brontothere's ram: a plate of bone from the nose, broadest at its blunt top.
fn ram(parts: &mut Parts) {
    sweep(
        &mut parts.head,
        &[
            (Vec3::new(2.14, 1.4, 0.), [0.27, 0.23]),
            (Vec3::new(2.36, 1.72, 0.), [0.15, 0.24]),
            (Vec3::new(2.5, 2.04, 0.), [0.1, 0.3]),
            (Vec3::new(2.59, 2.3, 0.), [0.085, 0.37]),
            (Vec3::new(2.63, 2.44, 0.), [0.055, 0.34]),
        ],
    );
}

fn four_tusks(look: &Look, parts: &mut Parts) {
    let p = |x, y, z| Vec3::new(x, y, z);
    // The long jaw, narrow as a trough.
    sweep(
        &mut parts.head,
        &[
            (p(1.9, 1.86, 0.), [0.25, 0.25]),
            (p(2.3, 1.6, 0.), [0.17, 0.17]),
            (p(2.72, 1.36, 0.), [0.115, 0.115]),
            (p(3.05, 1.18, 0.), [0.085, 0.085]),
        ],
    );
    for side in [-1., 1.] {
        let at = |x, y, z: f32| p(x, y, z * side);
        let upper = [
            at(2.28, 1.72, 0.19),
            at(2.7, 1.45, 0.27),
            at(3.1, 1.2, 0.32),
            at(3.42, 1.05, 0.33),
        ];
        spike(&mut parts.ivory, &upper, 0.085);
        let lower = [at(3., 1.2, 0.05), at(3.28, 1.07, 0.06)];
        spike(&mut parts.ivory, &lower, 0.045);
    }
    let root = p(2.26, 1.92, 0.);
    let mut trunk = Builder::default();
    sweep(
        &mut trunk,
        &[
            (root, [0.2, 0.22]),
            (p(2.62, 1.76, 0.), [0.2, 0.2]),
            (p(2.98, 1.46, 0.), [0.155, 0.155]),
            (p(3.24, 1.08, 0.), [0.12, 0.12]),
            (p(3.3, 0.68, 0.), [0.095, 0.095]),
            (p(3.2, 0.4, 0.), [0.08, 0.08]),
        ],
    );
    parts.trunk = Some((trunk, root));
    debug_assert!(look.beyond > 0.8);
}

fn brow_horn(parts: &mut Parts) {
    // A dome of thin bone, under a low pad of horn: no long horn was ever found, and the dome could
    // not have borne one (Titov et al. 2021).
    oval(
        &mut parts.head,
        Vec3::new(1.82, 1.32, 0.),
        Vec3::new(0.26, 0.17, 0.2),
    );
    sweep(
        &mut parts.horn,
        &[
            (Vec3::new(1.83, 1.38, 0.), [0.23, 0.18]),
            (Vec3::new(1.91, 1.53, 0.), [0.17, 0.14]),
            (Vec3::new(1.97, 1.66, 0.), [0.08, 0.075]),
        ],
    );
}

fn shaggy(s: Species, look: &Look, parts: &mut Parts) {
    let yak = s == Species::Yak;
    let (skirt, low) = if yak {
        ([-1.12, 0.98], 0.38)
    } else {
        ([-0.9, 0.84], 0.2)
    };
    look.skirt(&mut parts.body, skirt, low);
    // The beard under the throat.
    let [nx, ny, nh, nw] = look.rings[look.rings.len() - 2];
    if yak {
        oval(
            &mut parts.pale,
            Vec3::new(nx + 0.015, ny - 0.02, 0.),
            Vec3::new(0.075, 0.95 * nh, 1.02 * nw),
        );
    } else {
        oval(
            &mut parts.pale,
            Vec3::new(nx + 0.01, ny - 0.03, 0.),
            Vec3::new(0.06, 0.8 * nh, 0.95 * nw),
        );
        // The pale saddle behind the hump.
        parts.pale_back.sheet(12, 14, |around, along| {
            let (e, f) = (2. * along - 1., 2. * around - 1.);
            let [x, y, h, w] = section_through(look.rings, -0.26 + 0.33 * e);
            // Its edges sink into the coat.
            let k = 1.014 - 0.03 * (e * e + f * f).powi(2);
            let (s, c) = (1.05 * f).sin_cos();
            Vec3::new(x, y + k * h * c, k * w * s)
        });
    }
    for side in [-1., 1.] {
        let at = |x, y, z: f32| Vec3::new(x, y, z * side);
        if yak {
            let horn = [
                at(1.2, 1.32, 0.1),
                at(1.19, 1.36, 0.34),
                at(1.28, 1.5, 0.5),
                at(1.36, 1.71, 0.5),
                at(1.3, 1.88, 0.42),
            ];
            spike(&mut parts.horn, &horn, 0.066);
        } else {
            // The two bosses meet across the brow; the horns drop beside the cheeks and hook up.
            sweep(
                &mut parts.pale,
                &[
                    (at(1.07, 1.06, 0.01), [0.12, 0.03]),
                    (at(1.08, 1.06, 0.12), [0.12, 0.035]),
                    (at(1.08, 0.99, 0.21), [0.085, 0.04]),
                ],
            );
            let horn = [
                at(1.08, 1.0, 0.205),
                at(1.1, 0.83, 0.255),
                at(1.17, 0.72, 0.3),
                at(1.28, 0.72, 0.34),
                at(1.36, 0.82, 0.36),
            ];
            spike(&mut parts.horn, &horn, 0.052);
        }
    }
}

/// A leg whose haunch or shoulder rises out of the flank and thins evenly to the knee.
fn leg(stand: &Stand, side: f32, fore: bool) -> Leg {
    let mut leg = legs::footed(stand, side, fore);
    let limb = *leg.limb();
    let r = stand.thick;
    let long = limb.hip.y
        * match (stand.make, fore) {
            (Make::Hooves, true) => 0.125,
            (Make::Hooves, false) => 0.19,
            (_, true) => 0.165,
            (_, false) => 0.205,
        };
    let slim = if stand.make == Make::Hooves { 0.85 } else { 1. };
    let inward = |k: f32| Vec3::new(0., 0., -k * r * side);
    let top = limb.hip + Vec3::new(0., 0.16 * limb.hip.y, 0.) + inward(1.25);
    sweep(
        &mut leg.thigh,
        &[
            (top, [0.8 * long, 0.9 * r]),
            (limb.hip + inward(0.4), [long, 1.42 * r]),
            (
                limb.hip.lerp(limb.knee, 0.35) + inward(0.22),
                [0.9 * long, 1.45 * r],
            ),
            (
                limb.hip.lerp(limb.knee, 0.7),
                [0.4 * long + 0.72 * r, 1.22 * r],
            ),
            (limb.knee, [1.06 * r, 1.03 * r]),
        ],
    );
    oval(&mut leg.shin, limb.knee, Vec3::splat(1.02 * r));
    sweep(
        &mut leg.shin,
        &[
            (limb.knee, [1.05 * r, 1.02 * r]),
            (
                limb.knee.lerp(limb.ankle, 0.45),
                [0.95 * slim * r, 0.92 * slim * r],
            ),
            (limb.ankle, [0.93 * slim * r, 0.92 * slim * r]),
        ],
    );
    leg
}

/// The model of a giant; `None` for any other fossil.
pub fn model(s: Species) -> Option<Model> {
    let look = look(s)?;
    let mut parts = Parts::default();
    look.flesh(&mut parts);
    adorn(s, look, &mut parts);
    let pivot = look.pivot();
    let turns = if look.nod > 0. {
        Motion::Nod(pivot, look.nod)
    } else {
        Motion::Head(pivot, Style::Elephant)
    };
    let (tail, root) = look.tail();
    let horn = match s {
        Species::Arsinoitherium => [96, 82, 68],
        Species::Elasmotherium => [70, 58, 48],
        Species::Muskox => [112, 94, 74],
        _ => [64, 56, 50],
    };
    let mut model: Model = [
        (parts.body, look.hide, Motion::Still),
        (parts.head, look.hide, turns),
        (parts.dark, [38, 30, 27], turns),
        (parts.ivory, [226, 210, 168], turns),
        (parts.horn, horn, turns),
        (parts.pale, [186, 170, 146], turns),
        (parts.pale_back, [164, 138, 104], Motion::Still),
        (tail, look.hide, Motion::Swish(root, false)),
    ]
    .into_iter()
    .filter(|(b, ..)| !b.is_empty())
    .map(|(b, colour, motion)| (painted(b, colour), motion))
    .collect();
    if let Some((trunk, root)) = parts.trunk {
        model.push((painted(trunk, look.hide), Motion::Swing(root)));
    }
    let socks = if s == Species::Muskox {
        [172, 150, 118]
    } else {
        look.hide
    };
    for side in [-1., 1.] {
        for fore in [true, false] {
            let leg = leg(&look.stand, side, fore);
            leg.feathered(&mut model, look.hide, socks, look.nail);
        }
    }
    Some(model)
}
