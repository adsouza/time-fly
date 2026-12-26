//! The house in the middle of the Clos de Vougeot: the monks' vat house and cellar under steep roofs,
//! round a court, and the manor an abbot added in 1551. Vines all round.
use super::*;

const WALLS: Walls = Walls {
    wall: [222, 206, 172],
    trim: [204, 186, 150],
    roof: [132, 84, 64],
    pane: [62, 60, 60],
};

pub(super) fn house(s: &mut Site) {
    let manor = s.phase != Some("monks");
    s.block([150, 128, 92], [0., 0., 136., 128.], 0., LOW);
    s.block([198, 184, 152], [0., 0., 88., 84.], LOW - 0.1, LOW + 0.05);
    let cellar = Range {
        walls: WALLS,
        plan: [0., -26., 64., 27.],
        foot: 0.,
        eaves: 6.2,
        ridge: 20.,
        top: Top::Hip,
        rows: &[[2.4, 1.6]],
        wide: 0.7,
        bay: 6.,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    cellar.build(s);
    vats(s);
    if !manor {
        s.block(WALLS.wall, [-18., 35., 44., 1.], 0., 3.4);
        s.block(WALLS.wall, [30., 35., 16., 1.], 0., 3.4);
    } else {
        Range {
            plan: [4., 27., 44., 13.],
            eaves: 11.,
            ridge: 20.5,
            rows: &[[1.6, 2.6], [6.6, 2.8]],
            wide: 1.5,
            bay: 4.6,
            arched: false,
            dormers: true,
            chimneys: 4,
            ..cellar
        }
        .build(s);
        for x in [-18., 26.] {
            let p = Vec2::new(x, 27.);
            Range {
                plan: [x, 27., 11., 17.],
                eaves: 14.5,
                ridge: 26.,
                rows: &[[1.6, 2.6], [6.6, 2.8], [11.4, 1.6]],
                wide: 1.4,
                bay: 4.,
                arched: false,
                chimneys: 1,
                ..cellar
            }
            .build(s);
            s.post(DARK, p, &[(0.3, 25.6), (0.12, 26.6), (0., 28.4)], 6);
        }
        s.light(DARK, Vec3::new(4., LOW, 33.6), Vec2::Y, [3.4, 4.4], false);
        s.block(WALLS.trim, [4., 34., 6., 1.2], 5.2, 6.);
    }
    if s.phase == Some("now") {
        s.rod(DARK, Vec3::new(4., 20., 27.), Vec3::new(4., 26., 27.), 0.08);
        s.block([176, 40, 48], [5.4, 27., 2.6, 0.12], 23.8, 25.8);
    }
    vines(s);
}

/// The vat house: four low wings round a small yard, with a press in every corner.
fn vats(s: &mut Site) {
    let r = Range {
        walls: WALLS,
        plan: [-30., 8., 14., 40.],
        foot: 0.,
        eaves: 4.4,
        ridge: 13.,
        top: Top::Hip,
        rows: &[[1.4, 1.8]],
        wide: 1.,
        bay: 6.,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    r.build(s);
    Range {
        plan: [34., 5., 13., 34.],
        ..r
    }
    .build(s);
    s.light(OAK, Vec3::new(-22.98, LOW, 8.), Vec2::X, [3.4, 3.4], false);
    // A well, and casks along the wall.
    s.basin(WALLS.trim, Vec2::new(4., 4.), [1.7, LOW - 0.1, 1.3]);
    for i in 0..s.steps(9, 6, 0) {
        let p = Vec2::new(-14. + 2.2 * i as f32, -9.8);
        s.post(
            [150, 112, 76],
            p,
            &[(0.5, LOW), (0.7, LOW + 0.65), (0.5, LOW + 1.3)],
            8,
        );
    }
}

fn vines(s: &mut Site) {
    let leaf = [96, 126, 62];
    let n = s.steps(22, 22, 11);
    for i in 0..n {
        let z = -62. + 124. * i as f32 / (n - 1) as f32;
        let gap = z.abs() < 44.;
        for (x, l) in if gap {
            [(-56., 22.), (56., 22.)]
        } else {
            [(-34., 66.), (34., 66.)]
        } {
            s.block(leaf, [x, z, l, 0.8], LOW - 0.1, 1.7);
        }
    }
}
