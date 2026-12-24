//! Three bays, three storeys over a raised basement. The front third of
//! the left bay carries the stair. All dimensions are shares of the lot.
//! NYC LPC Rowhouse Manual, Italianate and neo-Grec rowhouses.
//! Baltimore's stand at the pavement's edge, a few marble steps up from it
//! ([Baltimore Heritage](https://baltimoreheritage.org/resources/anatomy-of-a-rowhouse/)).
use super::{Builder, Design, Mesh, Openings, Part, Vec3};

/// Where a rowhouse's front stands in its lot, and what its steps climb to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stoop {
    /// The front wall (the street is at 0.5).
    pub front: f32,
    /// The top step, as a share of the house's height.
    pub rise: f32,
    steps: usize,
    /// Whether iron rails run up beside the steps.
    pub railed: bool,
}

/// The stoop of a rowhouse `design`; `None` for any other design.
pub fn stoop(design: Design) -> Option<Stoop> {
    match design {
        Design::Brownstone => Some(Stoop {
            front: 0.28,
            rise: 0.16,
            steps: 6,
            railed: true,
        }),
        Design::MarbleRowhouse => Some(Stoop {
            front: 0.41,
            // The sidewalk, laid up to the wall, stands a step deep over the ground.
            rise: 0.1,
            steps: 4,
            railed: false,
        }),
        _ => None,
    }
}

/// The house of `design`, which must be a rowhouse ([`stoop`]).
pub fn brownstone(design: Design, distant: bool) -> Mesh {
    let stoop = stoop(design).expect("a rowhouse");
    let marble = design == Design::MarbleRowhouse;
    use Openings::*;
    use Part::*;
    let mut b = Builder::default();
    let v = Vec3::new;
    // Plain brick party walls, sash windows on the garden side and
    // dressed stone on the street side. The far tier keeps the setback.
    for side in [-0.5, 0.5] {
        let (start, end) = if side > 0. {
            (stoop.front, -0.5)
        } else {
            (-0.5, stoop.front)
        };
        b.polygon(
            &[
                v(side, 0., start),
                v(side, 0., end),
                v(side, 0.96, end),
                v(side, 0.96, start),
            ],
            Wall,
            distant,
        );
    }
    for (y, x) in [(0., -0.5), (0.96, 0.5)] {
        b.polygon(
            &[
                v(-x, y, -0.5),
                v(-x, y, stoop.front),
                v(x, y, stoop.front),
                v(x, y, -0.5),
            ],
            Roof,
            distant,
        );
    }
    let front = if marble { MarbleFront } else { BrownstoneFront };
    for (z, x, face) in [(stoop.front, 0.5, front), (-0.5, -0.5, BrownstoneRear)] {
        b.openings = face;
        b.polygon(
            &[v(-x, 0., z), v(x, 0., z), v(x, 0.96, z), v(-x, 0.96, z)],
            Wall,
            distant,
        );
    }
    if distant {
        return b.mesh();
    }

    b.openings = Cornice;
    b.cuboid(
        v(-0.5, 0.916, stoop.front - 0.01),
        v(0.5, 0.967, stoop.front + 0.03),
        Wall,
        Wall,
        false,
    );
    b.openings = None;
    b.cuboid(v(0.31, 0.94, -0.32), v(0.45, 1., -0.25), Wall, Roof, false);

    // Slightly narrower with each rise to avoid coincident side faces.
    b.openings = if marble { MarbleStep } else { Sandstone };
    let tread = (0.5 - stoop.front - 0.01) / (stoop.steps as f32 + 1.25);
    for i in 0..stoop.steps {
        let n = i as f32;
        b.cuboid(
            v(-0.47 + n * 0.002, 0.001 * n, stoop.front - 0.01),
            v(
                -0.196 - n * 0.002,
                stoop.rise * (n + 1.) / stoop.steps as f32,
                0.5 - tread * n,
            ),
            Wall,
            Wall,
            false,
        );
    }
    if !stoop.railed {
        return b.mesh();
    }
    b.openings = Iron;
    for x in [-0.452, -0.214] {
        b.cuboid(
            v(x - 0.013, 0.01, 0.475),
            v(x + 0.013, 0.12, 0.489),
            Wall,
            Wall,
            false,
        );
        let rail = |y| {
            [
                v(x - 0.008, y, 0.487),
                v(x + 0.008, y, 0.487),
                v(x + 0.008, y + 0.13, 0.275),
                v(x - 0.008, y + 0.13, 0.275),
            ]
        };
        b.skin(rail(0.101), rail(0.111), Wall);
    }
    b.mesh()
}
