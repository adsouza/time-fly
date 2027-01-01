//! Three big churches: one that a king was sorry about, one with a saint at each end, and one with the lid off.
use super::*;

const PLAIN: Look = Look {
    stone: CAEN,
    inside: [232, 224, 206],
    roof: LEAD,
    pane: PANE,
    glass: [[72, 98, 168], [176, 62, 58]],
    pointed: true,
    pictures: true,
};

/// Canterbury: 160 metres from one end to the other, and it changes its mind twice on the way.
pub(super) fn canterbury(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let round = phase == "lanfranc";
    let look = Look {
        pointed: !round,
        ..PLAIN
    };
    let nave = Church {
        look,
        west: -72.,
        bay: 7.2,
        bays: 8,
        cross: 11.,
        arm: 20.,
        wing: 0.,
        choir: if round { 2 } else { 8 },
        nave: 6.2,
        side: 11.6,
        chevet: 12.4,
        arcade: if round { 8. } else { 15. },
        aisle: if round { 10. } else { 17. },
        sill: if round { 14. } else { 18.4 },
        wall: if round { 20. } else { 25. },
        vault: 24.,
        ridge: if round { 26. } else { 31. },
        facets: 7,
        chapel: 0.,
        flying: 0,
        gallery: round,
        outer: None,
    };
    nave.build(s);
    let mid = Vec2::new(nave.stops()[0] + 5.5, 0.);
    if round {
        for side in [-1., 1.] {
            let p = Vec2::new(-75., 9. * side);
            tower(s, CAEN, p, 5., [0., 29., 29.6], &[[20., 5.]]);
            s.steep(LEAD, p, [6., 29., 35.], 4);
        }
        tower(s, CAEN, mid, 7., [18., 33., 33.6], &[[27., 4.]]);
        s.steep(LEAD, mid, [8., 33., 39.], 4);
        folk(s, &[(-86., 2.), (-84., -3.), (-88., 6.)], LOW);
        return;
    }
    // A second pair of arms further along, because the first pair was going so well.
    let x = nave.stops()[2] - 27.;
    s.block(CAEN, [x, 0., 10., 46.], 0., 19.);
    s.placed(Vec2::new(x, 0.), 0.5 * PI, |s| {
        s.ridged(LEAD, [0., 0., 47., 11.], 19., 6.)
    });
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        s.light(DARK, Vec3::new(x, 9., 23.1 * side), v, [6., 8.6], true);
        s.post(
            CAEN,
            Vec2::new(x - 6.4, 20. * side),
            &[(2.4, 0.), (2.4, 27.)],
            8,
        );
        s.steep(LEAD, Vec2::new(x - 6.4, 20. * side), [2.9, 27., 33.], 8);
    }
    // The end is called the Corona. It's where the top of his head went.
    let e = nave.stops()[2] + 15.;
    s.post(
        CAEN,
        Vec2::new(e, 0.),
        &[(6., 0.), (6., 21.)],
        s.steps(14, 10, 8),
    );
    s.post(
        LEAD,
        Vec2::new(e, 0.),
        &[(6.4, 20.9), (0., 24.)],
        s.steps(14, 10, 8),
    );
    let done = phase == "now";
    for side in [-1., 1.] {
        let p = Vec2::new(-75., 9.4 * side);
        if side < 0. && phase == "becket" {
            // One was old and one was new until 1834, and nobody was allowed to mention it.
            tower(s, CAEN, p, 5., [0., 34., 34.6], &[[22., 5.]]);
            s.steep(LEAD, p, [6., 34., 40.], 4);
        } else {
            tower(s, CAEN, p, 5.4, [0., 41., 48.], &[[21., 7.], [31., 7.]]);
        }
    }
    let l = PLAIN;
    s.light(OAK, Vec3::new(-80.2, LOW, 0.), Vec2::NEG_X, [4., 6.], true);
    s.light(
        l.pane,
        Vec3::new(-73.4, 10., 0.),
        Vec2::NEG_X,
        [8.4, 14.],
        true,
    );
    if phase == "becket" {
        // Its middle's still got its old hat on. People have walked here from everywhere, and they've brought wet feet.
        tower(s, CAEN, mid, 7., [18., 36., 36.6], &[[28., 5.]]);
        s.steep(LEAD, mid, [8., 36., 41.], 4);
        let who: Vec<_> = (0..16)
            .map(|i| (-84. - 1.9 * i as f32, 3. * odd(i) - 1.5))
            .collect();
        folk(s, &who, LOW);
        s.block(FLAGS, [-100., 0., 44., 7.], 0., 0.63);
    } else {
        tower(
            s,
            CAEN,
            mid,
            7.2,
            [18., 62., 72.],
            &[[32., 11.], [47., 12.]],
        );
        folk(
            s,
            &[(-86., 2.), (-84., -3.), (-88., 6.), (-90., -5.), (-83., 5.)],
            LOW,
        );
    }
    if done {
        // The square with grass in, where the monks walked round and round. Now it's a school.
        cloister(s, CAEN, [-36., -34., 42.]);
    }
    for i in 0..8 {
        let p = Vec2::new(-60. + 19. * i as f32, 34. + 6. * odd(i));
        tree(s, p, 12. + 4. * odd(i + 9), i);
    }
}

/// A covered walk round a square of grass: `[x, z]` its middle, and how wide it is.
fn cloister(s: &mut Site, c: Colour, [x, z, w]: [f32; 3]) {
    let h = 0.5 * w - 2.;
    s.block(TURF, [x, z, w - 8., w - 8.], 0., 0.64);
    for v in SIDES {
        let p = Vec2::new(x, z) + h * v;
        let size = if v.x != 0. { [4., w] } else { [w, 4.] };
        s.block(c, [p.x, p.y, size[0], size[1]], 0., 5.4);
        s.block(LEAD, [p.x, p.y, size[0] + 0.4, size[1] + 0.4], 5.4, 5.9);
        for t in bays(w - 9., s.steps(7, 5, 3)) {
            let q = Vec2::new(x, z) + (h - 2.03) * v + t * v.perp();
            s.light(DARK, point(q, 1.3), -v, [3., 3.7], true);
        }
    }
}

/// Durham, on a hook of the river: the first roof in the world to be ribs all the way down.
pub(super) fn durham(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let church = Church {
        look: Look {
            stone: MOOR,
            inside: [206, 188, 156],
            pointed: false,
            pictures: false,
            glass: CLEAR,
            ..PLAIN
        },
        west: -58.,
        bay: 7.6,
        bays: 7,
        cross: 12.,
        arm: 26.,
        wing: 0.,
        choir: 4,
        nave: 6.,
        side: 12.4,
        chevet: 12.4,
        arcade: 11.,
        aisle: 12.4,
        sill: 16.6,
        wall: 22.4,
        vault: 22.,
        ridge: 28.,
        facets: 0,
        chapel: 0.,
        flying: 0,
        gallery: true,
        outer: None,
    };
    church.build(s);
    let [a, _, e] = church.stops();
    let mid = Vec2::new(a + 6., 0.);
    let new = phase == "now";
    for side in [-1., 1.] {
        let p = Vec2::new(-63., 9.4 * side);
        let top = if phase == "building" { 23. } else { 44. };
        tower(
            s,
            MOOR,
            p,
            5.2,
            [0., top, if new { 48. } else { top + 0.6 }],
            &[[15., 4.], [27., 5.], [35., 6.]][..if top < 30. { 1 } else { 3 }],
        );
        if phase == "spires" {
            s.steep(LEAD, p, [5.6, 44., 66.], 8);
        }
    }
    if phase == "building" {
        // There's a crane, and the man who's got to go round in the wheel to make it work.
        let p = Vec2::new(-50., 24.);
        s.block(OAK, [p.x, p.y, 0.7, 0.7], 0.6, 22.);
        s.beam(OAK, point(p, 22.), point(p + Vec2::new(-9., -8.), 27.), 0.4);
        s.rod(
            DARK,
            point(p + Vec2::new(-9., -8.), 27.),
            point(p + Vec2::new(-9., -8.), 14.),
            0.06,
        );
        s.block(MOOR, [p.x - 9., p.y - 8., 1.4, 1.4], 12.8, 14.);
        folk(
            s,
            &[(-51., 27.), (-48., 26.), (-44., 25.), (-46., 28.)],
            0.62,
        );
        return;
    }
    // The Galilee: a room at the front with stripy arches, hanging over the edge. The Venerable Bede's in there.
    s.block(MOOR, [-75., 0., 14., 23.], 0., 8.6);
    s.block(LEAD, [-75., 0., 14.6, 23.6], 8.6, 9.2);
    for t in bays(20., 4) {
        s.light(
            DARK,
            Vec3::new(-82.02, 2.6, t),
            Vec2::NEG_X,
            [2., 4.6],
            false,
        );
    }
    // Nine altars across the end, in a row, so that nobody had to queue.
    let x = e + 5.4;
    s.block(MOOR, [x, 0., 11., 42.], 0., 22.);
    s.placed(Vec2::new(x, 0.), 0.5 * PI, |s| {
        s.ridged(LEAD, [0., 0., 43., 12.], 22., 6.)
    });
    s.medal(PANE, Vec3::new(x + 5.56, 15.6, 0.), Vec2::X, 5.);
    for t in bays(38., 9) {
        s.light(PANE, Vec3::new(x + 5.52, 3., t), Vec2::X, [2., 7.], true);
    }
    for z in [-21., 21.] {
        for dx in [-5., 5.] {
            let p = Vec2::new(x + dx, z);
            s.post(MOOR, p, &[(1.4, 0.), (1.4, 26.)], 8);
            s.steep(MOOR, p, [1.6, 26., 32.], 8);
        }
    }
    let top = if new { 66. } else { 40. };
    tower(
        s,
        MOOR,
        mid,
        7.,
        [20., top, top + 0.8],
        if new {
            &[[29., 11.], [46., 12.]]
        } else {
            &[[30., 6.]]
        },
    );
    if new {
        cloister(s, MOOR, [-30., 34., 44.]);
        // It takes three hundred and twenty-five steps to see how high up you are.
        folk(
            s,
            &[(-20., -20.), (-22., -21.), (-10., -24.), (2., -22.)],
            0.62,
        );
    } else {
        folk(s, &[(-20., -20.), (-22., -21.), (-10., -24.)], 0.62);
    }
    for i in 0..9 {
        let p = Vec2::new(-90. + 3. * odd(i), -32. + 8. * i as f32);
        tree(s, p, 11. + 5. * odd(i + 5), i);
    }
}

/// Fountains Abbey: a very large church where the weather comes in, and has for five hundred years.
pub(super) fn fountains(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let up = phase == "monks";
    let church = Church {
        look: Look {
            stone: MOOR,
            inside: [222, 212, 190],
            pictures: false,
            glass: CLEAR,
            ..PLAIN
        },
        west: -52.,
        bay: 5.8,
        bays: 11,
        cross: 10.,
        arm: 24.,
        wing: 0.,
        choir: 5,
        nave: 5.4,
        side: 10.6,
        chevet: 10.6,
        arcade: 9.,
        aisle: 10.,
        sill: 12.6,
        wall: 17.4,
        vault: 17.,
        ridge: 24.,
        facets: 0,
        chapel: 0.,
        flying: 0,
        gallery: false,
        outer: None,
    };
    let [a, b, e] = church.stops();
    if up {
        church.build(s);
    } else {
        // Henry the Eighth had the roof, because it was lead. And the bells. And the monks' dinner.
        s.block(
            TURF,
            [0.5 * (church.west + e), 0., e - church.west, 21.],
            0.,
            0.64,
        );
        for i in 0..=church.bays {
            let x = church.west + church.bay * i as f32;
            for side in [-1., 1.] {
                s.post(
                    MOOR,
                    Vec2::new(x, 5.4 * side),
                    &[(1., 0.5), (0.9, 7.4), (1.2, 8.)],
                    s.steps(12, 8, 6),
                );
                if i < church.bays {
                    let p = Vec2::new(x + 0.5 * church.bay, 5.4 * side);
                    church.arcade(s, p, Vec2::new(0., side), church.bay);
                    s.block(MOOR, [p.x, p.y, church.bay, 1.3], 9.4, 15.4 + 1.6 * odd(i));
                    s.light(
                        DARK,
                        Vec3::new(p.x, 11., 6.1 * side),
                        Vec2::new(0., side),
                        [1.4, 3.2],
                        false,
                    );
                }
            }
        }
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            s.walling(
                MOOR,
                [Vec2::new(-52., 10.6 * side), Vec2::new(a, 10.6 * side)],
                1.2,
                [0., 8.4],
            );
            for t in bays(a + 50., church.bays) {
                s.light(
                    DARK,
                    Vec3::new(0.5 * (a - 52.) + t, 3., 11.24 * side),
                    v,
                    [1.3, 3.6],
                    false,
                );
            }
            // One arm each side, with nothing on top.
            for x in [a, b] {
                s.walling(
                    MOOR,
                    [Vec2::new(x, 6. * side), Vec2::new(x, 23. * side)],
                    1.2,
                    [0., 15. + side],
                );
            }
            s.walling(
                MOOR,
                [Vec2::new(a, 23. * side), Vec2::new(b, 23. * side)],
                1.2,
                [0., 17.],
            );
            s.light(
                DARK,
                Vec3::new(0.5 * (a + b), 4., 23.64 * side),
                v,
                [2.4, 8.],
                false,
            );
        }
        s.walling(
            MOOR,
            [Vec2::new(b, -10.6), Vec2::new(e, -10.6)],
            1.2,
            [0., 12.],
        );
        s.walling(
            MOOR,
            [Vec2::new(b, 10.6), Vec2::new(e, 10.6)],
            1.2,
            [0., 9.],
        );
        // The end wall has a hole in it that you could fly a barn through.
        for side in [-1., 1.] {
            s.block(MOOR, [e, 8. * side, 1.4, 6.], 0., 20. + side);
        }
        s.walling(
            MOOR,
            [Vec2::new(-52., -6.), Vec2::new(-52., 6.)],
            1.3,
            [0., 21.],
        );
        s.light(DARK, Vec3::new(-52.7, 9., 0.), Vec2::NEG_X, [6., 10.], true);
        s.light(
            DARK,
            Vec3::new(-52.7, LOW, 0.),
            Vec2::NEG_X,
            [2.6, 4.6],
            false,
        );
    }
    // The abbot's tower. He'd just finished it.
    tower(
        s,
        tone(MOOR, 6),
        Vec2::new(0.5 * (a + b), -30.),
        6.,
        [0., 47., 50.],
        &[[7., 6.], [19., 6.], [30., 6.], [39., 5.]],
    );
    // The long room where all the wool went, 90 metres of it, with the river going under the end.
    let c = [-46., 57., 13., 90.];
    s.block(MOOR, c, 0., 11.);
    if up {
        s.placed(Vec2::new(c[0], c[1]), 0.5 * PI, |s| {
            s.ridged(SLATE, [0., 0., 91., 14.4], 11., 6.)
        });
    }
    for t in bays(88., 18) {
        for side in [-1., 1.] {
            let v = Vec2::new(side, 0.);
            s.light(
                DARK,
                Vec3::new(c[0] + 6.52 * side, 1.2, c[1] + t),
                v,
                [1.5, 3.],
                false,
            );
            s.light(
                DARK,
                Vec3::new(c[0] + 6.52 * side, 6.6, c[1] + t),
                v,
                [1.1, 2.6],
                false,
            );
        }
    }
    cloister_left(s, up);
    if up {
        let who: Vec<_> = (0..9).map(|i| (-32. + 2.2 * i as f32, 38.)).collect();
        for &(x, z) in &who {
            if s.near() {
                s.figure([238, 234, 224], Vec2::new(x, z), 0.64, 1.7);
            }
        }
        for i in 0..14 {
            sheep(s, Vec2::new(40. + 24. * odd(i), 40. + 26. * odd(i + 50)), i);
        }
    } else {
        folk(
            s,
            &[(-60., 2.), (-62., 0.), (-20., 1.), (-18., -1.), (10., 36.)],
            0.64,
        );
        for i in 0..10 {
            let p = Vec2::new(-64. + 14. * i as f32, -52. - 5. * odd(i));
            tree(s, p, 14. + 5. * odd(i + 3), i);
        }
    }
}

/// The monks' yard south of the church, with its rooms round it: whole, or up to your waist.
fn cloister_left(s: &mut Site, up: bool) {
    let hi = if up { 9. } else { 3.2 };
    for [x, z, l, w] in [
        [16., 34., 12., 44.],
        [-12., 64., 14., 30.],
        [6., 62., 14., 16.],
        [-30., 62., 12., 20.],
    ] {
        for v in SIDES {
            let (p, along) = if v.x != 0. {
                (Vec2::new(x + 0.5 * l * v.x, z), Vec2::new(0., 0.5 * w))
            } else {
                (Vec2::new(x, z + 0.5 * w * v.y), Vec2::new(0.5 * l, 0.))
            };
            s.walling(MOOR, [p - along, p + along], 1.1, [0., hi]);
        }
        if up {
            let long = l.max(w);
            let turn = if l > w { 0. } else { 0.5 * PI };
            s.placed(Vec2::new(x, z), turn, |s| {
                s.ridged(SLATE, [0., 0., long + 1., l.min(w) + 1.4], hi, 5.)
            });
        }
    }
    s.block(TURF, [-14., 32., 34., 34.], 0., 0.62);
}
