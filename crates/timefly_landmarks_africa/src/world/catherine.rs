//! Saint Catherine's Monastery under Mount Sinai: Justinian's granite walls round a church, a
//! mosque and a crowd of small whitewashed buildings. `+x` runs south-east by east and `+z`
//! south-west by south, uphill.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::{GILT, PATCH};
use super::levant_kit::nativity::pitched;
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

const HONEY: Colour = [216, 188, 142];
const NONE: [f32; 2] = [0., 0.];

const GRANITE: Colour = [186, 146, 112];
const DARK_GRANITE: Colour = [160, 122, 94];
const WHITE: Colour = [232, 224, 206];
const LEAD: Colour = [128, 132, 134];
const PANE: Colour = [66, 70, 76];
/// The walls' line, from the west corner round by the south.
const WALLS: [(f32, f32); 12] = [
    (-41., 35.),
    (-2., 32.5),
    (29., 29.),
    (30., 32.),
    (38., 31.),
    (39., 1.),
    (43., 1.),
    (44., -8.),
    (43., -22.),
    (48., -40.),
    (1., -40.),
    (-38., -40.),
];
const HIGH: f32 = 11.;
/// The church's axis: due east, so its porch looks west.
const CHURCH: (Vec2, f32) = (Vec2::new(9.5, -17.), -0.49);

pub(super) fn monastery(s: &mut Site) {
    let old = s.phase == Some("fortress");
    s.with_finish(Finish::Stone, |s| {
        walls(s);
        let (at, yaw) = CHURCH;
        let belfry = s.phase == Some("belfry");
        s.placed(at, yaw, |s| church(s, belfry));
    });
    if !old {
        s.placed(Vec2::new(-17., -6.), -0.25, mosque);
    }
    cells(s, old);
    for (x, z) in [(-30., -12.), (-32., 8.), (30., -3.)] {
        cypress(s, Vec2::new(x, z), 7.5);
    }
    // The bush that the monks hold to be Moses', by the church's east end.
    s.ring(GRANITE, Vec2::new(33., -28.), [1.6, 2.1], 0., 1.3);
    s.roundel(
        LEAF,
        [33., -28.],
        &[(1.4, 1.), (2.2, 2.2), (1.1, 3.4), (0., 3.8)],
    );
}

fn cypress(s: &mut Site, p: Vec2, h: f32) {
    let r = 0.13 * h;
    s.roundel(
        LEAF,
        p.into(),
        &[(0.5 * r, 0.), (r, 0.22 * h), (0.7 * r, 0.65 * h), (0., h)],
    );
}

fn walls(s: &mut Site) {
    let line = WALLS.map(Vec2::from);
    let gate = 11;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let mut runs = vec![(a, b, 0.)];
        if i == gate {
            // The old gate in the north-west wall, walled up but for a small door beside it.
            let at = |t: f32| a.lerp(b, t);
            runs = vec![
                (a, at(0.44), 0.),
                (at(0.44), at(0.485), 2.6),
                (at(0.485), b, 0.),
            ];
        }
        for (a, b, lo) in runs {
            segment(&mut s.m, GRANITE, a, b, lo, HIGH, 2.1);
        }
        let n = ((b - a).length() / 2.4) as usize;
        if s.near() {
            for k in 0..n {
                let (p, q) = ((k as f32 + 0.2) / n as f32, (k as f32 + 0.75) / n as f32);
                segment(
                    &mut s.m,
                    DARK_GRANITE,
                    a.lerp(b, p),
                    a.lerp(b, q),
                    HIGH,
                    HIGH + 0.9,
                    0.6,
                );
            }
        }
    }
    for p in line {
        s.block(GRANITE, [p.x, p.y, 2.6, 2.6], 0., HIGH + 0.2);
    }
    // Round towers at the corners, one of them Kléber's, built up again in 1801.
    for (x, z, r) in [(-39., -39., 3.4), (47., -39., 3.4), (-40., 34., 3.2)] {
        s.turn(GRANITE, [x, z], &[(r, 0.), (0.94 * r, HIGH + 1.4)]);
    }
    s.taper(
        DARK_GRANITE,
        [9.5, -41.8, 17., 5.],
        0.,
        HIGH + 1.6,
        [16., 3.6],
    );
}

/// A basilica of three aisles, a porch across its west end. Along `x` from the porch to the apse.
fn church(s: &mut Site, belfry: bool) {
    let (l, w) = (34., 15.6);
    s.block(PATCH, [0., 0., l - 1., w - 1.], 0., 0.64);
    s.room(
        GRANITE,
        [0., 0., l, w],
        1.,
        [0., 6.4],
        [[2., 3.6], NONE, NONE, NONE],
    );
    let n = s.steps(12, 8, 5);
    for side in [-1., 1.] {
        for i in 0..6 {
            let p = Vec2::new(-9.4 + 3.6 * i as f32, side * 3.5);
            let line = [(0.62, 0.64), (0.46, 1.2), (0.42, 4.6), (0.7, 5.4)];
            s.post(WHITE, p, &line, n);
        }
        s.block(GRANITE, [0., side * 3.5, l, 0.8], 5.4, 9.6);
        s.block(GRANITE, [side * 0.5 * (l - 0.9), 0., 0.9, 6.2], 6.4, 9.6);
        // The aisles' lean-to roofs, over their timbers.
        for (y, c) in [(6.4, TIMBER), (6.55, LEAD)] {
            s.block(c, [0., side * 5.9, l + 0.3, 4.4], y, y + 0.15);
        }
        let at = Vec3::new(0., 7., side * 3.9);
        s.lights(PANE, at, Vec2::Y * side, [5., 5.4], [0.9, 1.7]);
        let at = Vec3::new(0., 2.6, side * 0.5 * w);
        s.lights(PANE, at, Vec2::Y * side, [5., 5.4], [0.8, 1.7]);
        // Square towers either side of the porch.
        s.block(
            GRANITE,
            [-0.5 * l + 1.6, side * (0.5 * w - 0.4), 4.4, 4.4],
            0.,
            8.8,
        );
    }
    pitched(
        s,
        LEAD,
        [-0.5 * l - 0.2, 0.5 * l + 0.2],
        0.,
        4.2,
        [9.5, 12.2],
    );
    for side in [-1., 1.] {
        let tri = [(-3.9, 0.), (3.9, 0.), (0., 2.5)].map(Vec2::from);
        s.relief(
            GRANITE,
            Vec3::new(side * 0.5 * (l - 0.4), 9.6, 0.),
            Vec2::X * side,
            &tri,
            0.2,
        );
    }
    // The apse, with its gold mosaic turned toward the nave.
    s.roundel(
        GRANITE,
        [0.5 * l, 0.],
        &[(3.9, 0.), (3.9, 6.6), (2.6, 8.2), (0., 8.8)],
    );
    let line = arch(5.6, 6.6, false, s.steps(8, 4, 2));
    s.relief(
        GILT,
        Vec3::new(0.5 * l - 1., 0.9, 0.),
        Vec2::NEG_X,
        &line,
        0.06,
    );
    s.block(GILT, [0.5 * l - 5.4, 0., 0.3, 6.], 0.64, 3.4);
    if belfry {
        // Three open storeys on the north tower, given from Russia.
        let (x, z) = (-0.5 * l + 1.6, -(0.5 * w - 0.4));
        for (i, (size, lo, hi)) in [(4., 8.8, 12.8), (3.5, 12.8, 16.4), (2.9, 16.4, 19.2)]
            .into_iter()
            .enumerate()
        {
            let at = [x, z, size, size];
            s.room(WHITE, at, 0.6, [lo, hi], [[1.5, hi - lo - 0.9]; 4]);
            s.block(WHITE, [x, z, size + 0.5, size + 0.5], hi - 0.25, hi);
            let bell = [(0.55, lo + 1.), (0.35, lo + 1.7), (0., lo + 1.9)];
            if i < 2 {
                s.roundel([120, 98, 58], [x, z], &bell);
            }
        }
        s.dome_on(LEAD, [x, z], 19.2, 1.2, 1.3);
        s.block(GILT, [x, z, 0.12, 0.12], 20.4, 22.2);
        s.block(GILT, [x, z, 0.12, 0.9], 21.3, 21.5);
    }
}

/// A plain hall, 7 m high, with its square minaret standing apart.
fn mosque(s: &mut Site) {
    s.block(WHITE, [0., 0., 10.6, 7.4], 0., 6.4);
    s.block(ROOF, [0., 0., 10.9, 7.7], 6.4, 7.);
    let at = Vec3::new(0., 2.2, -3.7);
    s.lights(PANE, at, Vec2::NEG_Y, [3., 3.], [1., 2.]);
    let p = [-8.4, 1.];
    s.block(WHITE, [p[0], p[1], 3., 3.], 0., 8.6);
    s.block(WHITE, [p[0], p[1], 3.7, 3.7], 8.6, 9.);
    s.block(WHITE, [p[0], p[1], 2.1, 2.1], 9., 11.6);
    s.dome_on(WHITE, p, 11.6, 1., 1.1);
    s.block(DARK, [p[0], p[1], 0.1, 0.1], 12.6, 13.4);
}

/// Cells, stores, the refectory and, along the south wall, the library's long block.
fn cells(s: &mut Site, old: bool) {
    let tone = |i: usize| [WHITE, PLASTER, MUD, HONEY][i % 4];
    for (i, (at, hi)) in [
        ([36., -16., 11., 9.], 7.),
        ([38., -31., 13., 13.], 8.6),
        ([36., 8., 5., 17.], 7.4),
        ([-13.5, 7., 17., 9.], 6.6),
        ([9., 6., 15., 9.], 5.8),
        ([25., 2., 11., 13.], 6.8),
        ([-28., -26., 8., 6.], 5.2),
        ([-34., 20., 6., 20.], 6.4),
        ([-19., -26., 7., 9.], 5.6),
    ]
    .into_iter()
    .enumerate()
    {
        let [x, z, l, w] = at;
        let hi = if old { hi - 1.6 } else { hi };
        s.block(tone(i), at, 0., hi);
        s.block(ROOF, [x, z, l + 0.5, w + 0.5], hi, hi + 0.3);
        if s.near() {
            for (out, off, long) in [
                (Vec2::NEG_X, 0.5 * l, w),
                (Vec2::NEG_Y, 0.5 * w, l),
                (Vec2::X, 0.5 * l, w),
                (Vec2::Y, 0.5 * w, l),
            ] {
                let at = Vec3::new(x, hi - 2.2, z) + point(out * off, 0.);
                let n = (long / 3.2).floor();
                s.lights(PANE, at, out, [n, 3.], [0.8, 1.2]);
            }
        }
    }
    // Its three storeys are the twentieth century's; lower rooms stood there before.
    let old = s.phase != Some("belfry");
    let hi = if old { 6. } else { 12.2 };
    let at = [-4., 24.5, 66., 9.];
    s.block(if old { MUD } else { WHITE }, at, 0., hi);
    s.block(ROOF, [-4., 24.5, 66.6, 9.6], hi, hi + 0.35);
    let n = s.steps(17, 9, 0) as f32;
    let floors = if old { 1 } else { 3 };
    for i in 0..floors {
        let at = Vec3::new(-4., 1.4 + 3.9 * i as f32, 20.);
        // A gallery of arches along every floor.
        s.lights(PANE, at, Vec2::NEG_Y, [n, 64. / n.max(1.)], [2., 2.6]);
        let y = 0.7 + 3.9 * i as f32;
        s.block(TIMBER, [-4., 19.4, 66., 1.2], y, y + 0.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocked(m: &Model, p: Vec3) -> bool {
        m.colliders.iter().any(|c| {
            let d = p - c.centre;
            let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
            flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
        })
    }

    fn stopped(m: &Model, a: Vec3, b: Vec3) -> Option<Vec3> {
        let n = (3. * (b - a).length()).ceil() as usize;
        (0..=n)
            .map(|i| a.lerp(b, i as f32 / n as f32))
            .find(|p| blocked(m, *p))
    }

    #[test]
    fn the_nave_lets_a_fly_through() {
        let nave = |x: f32| point(Vec2::new(9.5, -17.) + Vec2::from_angle(-0.49) * x, 2.);
        let m = crate::world::build(
            "saint-catherines-monastery",
            Some("belfry"),
            None,
            Lod::Full,
        )
        .unwrap();
        assert_eq!(stopped(&m, nave(-19.), nave(8.)), None);
    }
}
