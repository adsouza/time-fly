//! The made-up companies whose containers the trucks carry.

/// A company's name, and the colours (sRGB) of its containers and of the letters on them.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Livery {
    pub name: &'static str,
    pub ground: [u8; 3],
    pub ink: [u8; 3],
    /// Painted on with the container the wrong way up.
    pub flipped: bool,
    pub stroke: Option<Stroke>,
}

/// A line painted under a name, and its colour.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Stroke {
    /// The crests of two dunes.
    Dunes([u8; 3]),
    /// A river's bends.
    River([u8; 3]),
}

impl Stroke {
    pub fn colour(self) -> [u8; 3] {
        match self {
            Stroke::Dunes(colour) | Stroke::River(colour) => colour,
        }
    }

    /// How high the line runs `t` of the way along it, from -1 up to 1.
    pub fn height(self, t: f32) -> f32 {
        let turn = std::f32::consts::TAU * t;
        match self {
            Stroke::Dunes(_) => turn.sin().abs() * 2.0 - 1.0,
            Stroke::River(_) => (turn * 2.5).sin(),
        }
    }
}

const WHITE: [u8; 3] = [240, 238, 230];

const fn livery(name: &'static str, ground: [u8; 3], ink: [u8; 3]) -> Livery {
    Livery {
        name,
        ground,
        ink,
        flipped: false,
        stroke: None,
    }
}

/// Sahara and Congo are rivals of a web shop that is named after a river too.
pub const LIVERIES: [Livery; 12] = [
    livery("PEPPY KOALA", [0, 104, 110], WHITE),
    Livery {
        stroke: Some(Stroke::Dunes([246, 158, 40])),
        ..livery("sahara", [40, 64, 92], WHITE)
    },
    Livery {
        stroke: Some(Stroke::River([28, 112, 150])),
        ..livery("congo", [196, 154, 104], [34, 32, 30])
    },
    livery("SLOW BOAT LINES", [22, 58, 116], WHITE),
    livery("PROBABLY BANANAS", [226, 178, 34], [70, 44, 20]),
    livery("STUCK SIDEWAYS SHIPPING", [34, 104, 62], WHITE),
    livery("OTHER SOCK EXPRESS", [188, 84, 28], WHITE),
    Livery {
        flipped: true,
        ..livery("THIS SIDE UP", [150, 36, 34], WHITE)
    },
    livery("SNAIL MAIL OVERNIGHT", [164, 168, 170], [28, 44, 84]),
    livery("FLYPAPER RECALL DEPT", [112, 62, 46], [244, 214, 140]),
    livery("HEAVY FEATHERS CO", [206, 204, 196], [156, 34, 44]),
    livery("BUZZ FREIGHT", [44, 46, 52], [250, 200, 50]),
];

/// Every livery's side of a container on one texture: its size and a side's (texels). The sides
/// fill it row by row.
pub const ATLAS: [u32; 2] = [2048, 1440];
pub const SIDE: [u32; 2] = [1024, 240];

/// The top left texel of `livery`'s side.
pub fn origin(livery: usize) -> [u32; 2] {
    let columns = ATLAS[0] / SIDE[0];
    let k = livery as u32;
    [k % columns * SIDE[0], k / columns * SIDE[1]]
}

const _: () = assert!(LIVERIES.len() as u32 * SIDE[0] * SIDE[1] == ATLAS[0] * ATLAS[1]);

/// The livery of the container on the truck of number `id`: Sahara and Congo deliver
/// everywhere, every third truck, and the others take turns.
pub fn of(id: u32) -> usize {
    let [turn, place] = [id as usize / 3, id as usize % 3];
    match place {
        0 => 1 + turn % 2,
        // Every number but 1 and 2.
        _ => match (2 * turn + place - 1) % (LIVERIES.len() - 2) {
            0 => 0,
            other => other + 2,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_livery_has_its_own_place_on_the_texture() {
        for k in 0..LIVERIES.len() {
            let [x, y] = origin(k);
            assert!(x + SIDE[0] <= ATLAS[0] && y + SIDE[1] <= ATLAS[1]);
            assert!((0..k).all(|j| origin(j) != [x, y]));
        }
    }

    #[test]
    fn a_stroke_stays_within_its_height() {
        for stroke in LIVERIES.iter().filter_map(|l| l.stroke) {
            let heights = (0..=100).map(|k| stroke.height(k as f32 / 100.0));
            assert!(heights.clone().all(|h| (-1.01..=1.01).contains(&h)));
            assert!(heights.clone().any(|h| h > 0.9) && heights.clone().any(|h| h < -0.9));
        }
    }

    #[test]
    fn sahara_and_congo_have_every_third_truck_and_the_others_take_turns() {
        assert_eq!(
            [of(0), of(3), of(6)].map(|k| LIVERIES[k].name),
            ["sahara", "congo", "sahara"]
        );
        let mut trucks = [0; LIVERIES.len()];
        (0..30).for_each(|id| trucks[of(id)] += 1);
        assert_eq!(trucks, [2, 5, 5, 2, 2, 2, 2, 2, 2, 2, 2, 2]);
    }
}
