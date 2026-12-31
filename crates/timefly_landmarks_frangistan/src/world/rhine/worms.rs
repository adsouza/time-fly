//! The synagogue of Worms, begun in 1034 and burnt and built again more than once: a hall on two columns,
//! a hall for women beside it, a small round-ended school for Rashi, and a stair down to the ritual bath.
//! `+x` is east, toward the ark.
use super::*;

const STONE: Colour = [186, 140, 112];
const WASH: Colour = [222, 208, 180];
const WALLS: Walls = Walls {
    wall: WASH,
    trim: STONE,
    roof: SLATE,
    pane: PANE,
};

pub(super) fn synagogue(s: &mut Site) {
    s.block(FLAGS, [-4., 5., 56., 58.], 0., 0.62);
    s.block(TURF, [-22., 8., 18., 40.], 0., LOW);
    bath(s);
    if s.phase == Some("ruined") {
        ruins(s);
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        hall(s);
        women(s);
        if s.phase != Some("first") {
            school(s);
        }
    });
    if s.phase == Some("rebuilt") {
        // The museum in the cellars of the old hall for dancing.
        house(
            s,
            Walls {
                roof: TILES,
                ..WALLS
            },
            [6., 26., 20., 11.],
            [7.4, 13.],
        );
    }
    for (i, [x, z, h]) in [[-26., 20., 11.], [-19., -8., 8.], [19., 22., 9.]]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), h, i);
    }
}

fn hall(s: &mut Site) {
    let plan = [0., 0., 17., 12.4];
    s.block(WASH, plan, 0., 9.);
    s.ridged(SLATE, [0., 0., 17.8, 13.2], 9., 6.4);
    for x in [-1., 1.] {
        // Quoins of red stone.
        for z in [-1., 1.] {
            s.block(STONE, [x * 8.4, z * 6.1, 1., 1.], 0., 9.);
        }
        for u in [-3.4, 3.4] {
            s.light(
                PANE,
                Vec3::new(x * 8.5, 3.6, u),
                Vec2::new(x, 0.),
                [1.3, 3.8],
                false,
            );
        }
        s.medal(PANE, Vec3::new(x * 8.52, 11., 0.), Vec2::new(x, 0.), 0.6);
    }
    for x in [-5., 0., 5.] {
        s.light(STONE, Vec3::new(x, 3.1, 6.2), Vec2::Y, [2., 4.7], false);
        s.light(PANE, Vec3::new(x, 3.4, 6.26), Vec2::Y, [1.4, 4.1], false);
    }
    // The Romanesque doorway of 1175, with a column on each side.
    let at = Vec3::new(-6.4, 0.64, -6.2);
    s.light(STONE, at, Vec2::NEG_Y, [3.6, 4.4], false);
    s.light(OAK, at - Vec3::Z * 0.08, Vec2::NEG_Y, [1.7, 3.2], false);
    for u in [-1.3, 1.3] {
        s.post(
            STONE,
            Vec2::new(-6.4 + u, -6.5),
            &[(0.2, 0.62), (0.18, 3.)],
            8,
        );
    }
    // The niche for the scrolls stands out of the east wall.
    s.block(STONE, [8.9, 0., 1.4, 3.], 0., 5.4);
    s.taper(SLATE, [8.9, 0., 1.6, 3.2], 5.4, 6.6, [0.2, 3.2]);
}

fn women(s: &mut Site) {
    s.block(WASH, [3., -11.8, 11., 11.4], 0., 8.);
    s.ridged(SLATE, [3., -11.8, 11.6, 12.], 8., 5.6);
    for z in [-14.8, -9.] {
        s.light(PANE, Vec3::new(8.5, 3., z), Vec2::X, [1.2, 3.8], true);
        s.light(PANE, Vec3::new(-2.5, 3., z), Vec2::NEG_X, [1.2, 3.8], true);
    }
    if s.phase == Some("first") {
        return;
    }
    // A porch before both halls.
    s.block(STONE, [-4.4, -11.4, 3.8, 4.4], 0., 4.6);
    s.taper(SLATE, [-4.4, -11.4, 4.2, 4.8], 4.6, 6.8, [0.3, 0.3]);
    s.light(
        OAK,
        Vec3::new(-6.3, 0.64, -11.4),
        Vec2::NEG_X,
        [1.6, 3.],
        false,
    );
}

/// The study of 1624, built again in 1855, where people say that Rashi sat and taught.
fn school(s: &mut Site) {
    s.block(WASH, [-11.2, 1.4, 5.4, 6.6], 0., 5.);
    s.taper(SLATE, [-11.2, 1.4, 5.8, 7.], 5., 7.8, [5.8, 0.3]);
    s.post(
        WASH,
        Vec2::new(-14., 1.4),
        &[(3.2, 0.), (3.2, 5.)],
        s.steps(16, 10, 6),
    );
    s.steep(
        SLATE,
        Vec2::new(-14., 1.4),
        [3.5, 5., 7.8],
        s.steps(16, 10, 6),
    );
    for turn in [2.4_f32, 3.15, 3.9] {
        let v = Vec2::from_angle(turn);
        s.light(
            PANE,
            point(Vec2::new(-14., 1.4) + v * 3.2, 1.7),
            v,
            [0.8, 1.8],
            false,
        );
    }
}

/// The way down to the bath of 1186, under a roof level with the yard.
fn bath(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        s.ring(STONE, Vec2::new(-12., 15.), [0.9, 1.7], 0., 1.5);
        s.block(STONE, [-7., 15., 6.6, 3.4], 0., 1.5);
        s.block(DARK, [-7., 15., 5.8, 2.4], 1.4, 1.54);
        for i in 0..if s.near() { 6 } else { 0 } {
            s.block(
                STONE,
                [-4.4 - 0.7 * i as f32, 15., 0.5, 2.3],
                1.5,
                1.6 - 0.008 * i as f32,
            );
        }
    });
}

/// Heaps of stone and the feet of walls, as they lay from 1938 until people could bear to look for the
/// pieces.
fn ruins(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        s.rooms_broken(STONE, [0., 0., 17., 12.4], 0.9, 2.4);
        s.rooms_broken(STONE, [3., -11.8, 11., 11.], 0.9, 1.8);
        s.block(STONE, [-8., 5.6, 1., 1.6], 0., 5.4);
        s.block(STONE, [8., -5.4, 1., 2.], 0., 4.4);
        let n = s.steps(26, 14, 6);
        for i in 0..n {
            let v = radial(i * 7, 26) * (2. + 5.4 * unit(61, i as u32));
            s.boulder(
                STONE,
                v * Vec2::new(1., 0.7),
                LOW,
                0.5 + 0.5 * unit(67, i as u32),
            );
        }
    });
}
