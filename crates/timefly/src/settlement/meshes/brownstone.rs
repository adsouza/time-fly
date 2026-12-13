//! Three bays, three storeys over a raised basement. The front third of
//! the left bay carries the stair. All dimensions are shares of the lot.
//! NYC LPC Rowhouse Manual, Italianate and neo-Grec rowhouses.
use super::{Builder, Mesh, Openings, Part, Vec3};

pub(in crate::settlement) const FRONT: f32 = 0.28;
pub(in crate::settlement) const STOOP: f32 = 0.16;

pub(in crate::settlement) fn brownstone(distant: bool) -> Mesh {
    use Openings::*;
    use Part::*;
    let mut b = Builder::default();
    let v = Vec3::new;
    // Plain brick party walls, sash windows on the garden side and
    // dressed stone on the street side. The far tier keeps the setback.
    for side in [-0.5, 0.5] {
        let (start, end) = if side > 0. {
            (FRONT, -0.5)
        } else {
            (-0.5, FRONT)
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
                v(-x, y, FRONT),
                v(x, y, FRONT),
                v(x, y, -0.5),
            ],
            Roof,
            distant,
        );
    }
    for (z, x, face) in [(FRONT, 0.5, BrownstoneFront), (-0.5, -0.5, BrownstoneRear)] {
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
    b.cuboid(v(-0.5, 0.916, 0.27), v(0.5, 0.967, 0.31), Wall, Wall, false);
    b.openings = None;
    b.cuboid(v(0.31, 0.94, -0.32), v(0.45, 1., -0.25), Wall, Roof, false);

    // Slightly narrower with each rise to avoid coincident side faces.
    b.openings = Sandstone;
    for i in 0..6 {
        let n = i as f32;
        b.cuboid(
            v(-0.47 + n * 0.002, 0.001 * n, 0.27),
            v(-0.196 - n * 0.002, STOOP * (n + 1.) / 6., 0.5 - 0.029 * n),
            Wall,
            Wall,
            false,
        );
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
