//! By the water, in Senegal: an aeroplane with boots on, a church, an island with a bath in it, and a fort.
use super::*;

const RIVER: Colour = [112, 152, 142];
const SAND: Colour = [236, 216, 176];

/// A long thin fishing boat with a painted side.
fn pirogue(s: &mut Site, p: Vec2, turn: f32, lo: f32, i: usize) {
    let c: Colour = [
        [72, 122, 172],
        [226, 182, 72],
        [86, 152, 102],
        [206, 82, 62],
    ][i % 4];
    s.placed(p, turn, |s| {
        let side = [
            (-6.4, 0.),
            (-4.6, 0.8),
            (4., 0.8),
            (6.8, 0.),
            (4., -0.8),
            (-4.6, -0.8),
        ];
        s.polygon(WHITE, &side.map(Vec2::from), lo - 0.2, lo + 0.5);
        s.polygon(
            c,
            &side.map(|(x, z)| Vec2::new(1.03 * x, 1.03 * z)),
            lo + 0.45,
            lo + 0.85,
        );
        s.polygon(
            OAK,
            &side.map(|(x, z)| Vec2::new(0.9 * x, 0.72 * z)),
            lo + 0.8,
            lo + 0.9,
        );
    });
}

/// A long house with a pitched roof, a row of doors and a front at `+z`.
fn shed(s: &mut Site, [wall, roof]: [Colour; 2], [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    s.block(wall, [x, z, l, w], lo - 1., lo + h);
    s.ridged(roof, [x, z, l + 0.9, w + 1.1], lo + h - 0.1, 0.26 * w);
    let n = (l / 3.6) as usize;
    for k in 0..if s.near() { n } else { 0 } {
        let u = l * ((k as f32 + 0.5) / n as f32 - 0.5);
        for d in [-1., 1.] {
            s.patch(
                [92, 112, 122],
                Vec3::new(x + u, lo, z + d * (0.5 * w + 0.05)),
                Vec2::new(0., d),
                [-0.55, 0.55],
                [0.1, 2.3_f32.min(h - 0.4)],
            );
        }
    }
}

/// A Latécoère 28 with floats on. Its nose is at `+x`.
fn seaplane(s: &mut Site, lo: f32) {
    let (silver, red): (Colour, Colour) = ([216, 214, 206], [186, 62, 48]);
    for d in [-1., 1.] {
        let z = 1.9 * d;
        let float = [
            (-4.4, 0.),
            (-3.4, 0.5),
            (3.6, 0.55),
            (5.2, 0.),
            (3.6, -0.55),
            (-3.4, -0.5),
        ];
        s.polygon(
            silver,
            &float.map(|(x, v)| Vec2::new(x, z + v)),
            lo - 0.3,
            lo + 0.7,
        );
        for x in [-1.8, 1.8] {
            s.rod(
                OAK,
                Vec3::new(x, lo + 0.6, z),
                Vec3::new(0.6 * x, lo + 2.3, 0.5 * d),
                0.1,
            );
            s.rod(
                OAK,
                Vec3::new(x, lo + 0.7, z),
                Vec3::new(x, lo + 4.4, 4.6 * d),
                0.08,
            );
        }
    }
    s.block(red, [-0.4, 0., 8., 1.6], lo + 2.1, lo + 4.);
    s.taper(red, [-6.6, 0., 5., 1.5], lo + 2.5, lo + 3.9, [5., 0.4]);
    s.rod(
        silver,
        Vec3::new(3.4, lo + 3.1, 0.),
        Vec3::new(5.4, lo + 3.1, 0.),
        0.8,
    );
    s.block(silver, [0.6, 0., 3.1, 19.2], lo + 4., lo + 4.3);
    s.block(red, [-8.3, 0., 1.8, 5.6], lo + 3.5, lo + 3.7);
    s.block(red, [-8.5, 0., 1.6, 0.2], lo + 3.5, lo + 5.5);
    s.rod(
        OAK,
        Vec3::new(5.6, lo + 1.5, -0.3),
        Vec3::new(5.6, lo + 4.7, 0.3),
        0.1,
    );
    for k in 0..4 {
        for d in [-1., 1.] {
            s.patch(
                DARK,
                Vec3::new(-2.4 + 1.4 * k as f32, lo, 0.84 * d),
                Vec2::new(0., d),
                [-0.35, 0.35],
                [3.1, 3.7],
            );
        }
    }
}

/// The Hydrobase at Saint-Louis. The river's at `+z` and the sea's behind you, making a noise.
pub(super) fn hydrobase(s: &mut Site) {
    let fly = s.phase == Some("fly");
    let river = |p: Vec2| p.y - 22. - 3. * (0.05 * p.x).sin();
    let sea = |p: Vec2| -72. - p.y + 3. * (0.06 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 2.4 * ease(3., -9., river(p)) * ease(3., -12., sea(p)) + 0.14 * slow(p, 0.09)
    };
    ground(s, [112., 96.], [112, 96], high, |p, y, _| {
        if y < LOW + 0.5 {
            return if p.y > 0. { RIVER } else { [72, 132, 152] };
        }
        mix([242, 226, 190], SAND, 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = LOW + 2.4;
    // A slope, so that an aeroplane can walk into the river and not fall in.
    for k in 0..5 {
        let t = k as f32;
        s.block(
            [186, 180, 168],
            [0., 8. + 2. * t, 9., 2.1],
            LOW - 0.8,
            y + 0.66 - 0.5 * t,
        );
    }
    if fly {
        for (i, x) in [-44., -22.].into_iter().enumerate() {
            s.block([196, 190, 172], [x, -16., 19., 22.], y - 1., y + 6.2);
            s.ridged([152, 156, 156], [x, -16., 20., 23.], y + 6.1, 3.4);
            s.patch(DARK, Vec3::new(x, y, -4.94), Vec2::Y, [-7.6, 7.6], [0., 5.]);
            s.block(
                [206, 72, 52],
                [x, -4.8, 6., 0.12],
                y + 5.3,
                y + 6. - 0.1 * i as f32,
            );
        }
        shed(s, [WHITE, [176, 92, 68]], [34., -18., 24., 9.], y, 3.8);
        s.placed(Vec2::new(18., 52.), -0.5, |s| seaplane(s, LOW + 0.1));
        // That's the wet it's left behind. It's going very fast.
        for i in 0..s.steps(26, 14, 0) {
            let t = i as f32;
            let p = Vec2::new(11. - 1.3 * t, 48. - 0.72 * t) + 1.6 * Vec2::new(odd(i), odd(i + 9));
            if river(p) > 3. {
                s.boulder([236, 242, 240], p, LOW - 0.2, 0.7 - 0.01 * t);
            }
        }
        for i in 0..16 {
            let x = -14. + 2.6 * i as f32;
            folk(s, &[(x, 11. + 3. * odd(i))], high(Vec2::new(x, 12.)));
        }
        // Sacks. It's all letters. Somebody's only written to say it's hot.
        for i in 0..7 {
            let p = Vec2::new(7. + 1. * i as f32, 6. + 1.4 * odd(i));
            s.boulder([206, 182, 132], p, y - 0.1, 0.5);
        }
        s.rod(
            OAK,
            Vec3::new(20., y - 0.3, -6.),
            Vec3::new(20., y + 9., -6.),
            0.12,
        );
        s.block([232, 102, 62], [21.4, -6., 2.8, 0.5], y + 8.2, y + 8.9);
    } else {
        // A stone that remembers. It's got his face on, and he's looking at the river.
        s.block([196, 190, 180], [0., -2., 7., 5.], y - 0.6, y + 0.66);
        s.taper(WHITE, [0., -2.4, 3.2, 1.2], y + 0.6, y + 5.2, [2.2, 0.9]);
        s.medal([142, 102, 66], Vec3::new(0., y + 3.7, -1.84), Vec2::Y, 0.66);
        s.patch(
            [82, 86, 92],
            Vec3::new(0., y, -1.76),
            Vec2::Y,
            [-0.9, 0.9],
            [1.3, 2.5],
        );
        folk(s, &[(-2., 3.), (0., 4.), (2., 3.)], y);
        for i in 0..11 {
            let x = -78. + 14.5 * i as f32;
            pirogue(
                s,
                Vec2::new(x, 26. + 4. * odd(i)),
                1.4 + 0.4 * odd(i),
                LOW + 0.1,
                i,
            );
        }
        for (i, x) in [-64., -44., -26., 28., 46., 66.].into_iter().enumerate() {
            let c: Colour = [[232, 216, 186], [206, 186, 156], [186, 206, 206]][i % 3];
            let z = -30. + 9. * odd(i);
            s.block(c, [x, z, 11., 9.], y - 0.8, y + 3.4 + 2.6 * (i % 2) as f32);
            s.patch(
                DARK,
                Vec3::new(x, y, z + 4.55),
                Vec2::Y,
                [-0.6, 0.6],
                [0., 2.1],
            );
        }
        for i in 0..9 {
            let p = Vec2::new(-60. + 14. * i as f32, 8. + 6. * odd(i));
            if p.x.abs() > 9. {
                folk(s, &[(p.x, p.y)], high(p));
            }
        }
    }
    for i in 0..9 {
        let p = Vec2::new(-96. + 24. * i as f32, -44. - 10. * odd(i));
        palm(s, p, high(p), 7. + 2. * odd(i));
    }
}

/// Carabane. The church goes along `x` with its door at the `+x` end, and the beach is at `+z`.
pub(super) fn carabane(s: &mut Site) {
    let phase = s.phase.unwrap_or("new");
    let empty = phase == "empty";
    let wet = |p: Vec2| p.y - 46. - 4. * (0.05 * p.x).sin();
    let high = |p: Vec2| LOW + 2.4 * ease(3., -10., wet(p)) + 0.2 * slow(p, 0.07);
    ground(s, [104., 88.], [88, 74], high, |p, y, _| {
        if y < LOW + 0.5 {
            return [112, 156, 156];
        }
        if wet(p) > -14. {
            return SAND;
        }
        mix([222, 200, 156], [156, 162, 96], 0.45 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 2.4;
    let wall: Colour = if empty {
        [206, 186, 156]
    } else {
        [236, 222, 192]
    };
    let roof: Colour = if empty { [156, 102, 78] } else { [192, 96, 70] };
    let (l, w, h) = (23., 8.4, 6.2);
    s.block(
        [176, 162, 146],
        [0., 0., l + 1.4, w + 1.4],
        y - 1.,
        y + 0.66,
    );
    let v = y + 0.6;
    if empty {
        // You can see right in, and so can the rain.
        s.broken(wall, [0., 4., l, 0.6], v, 5.6);
        s.block(wall, [0., -4., l, 0.6], v, v + h);
        s.block(wall, [-11.2, 0., 0.6, w], v, v + h);
        for x in [-8., -4., 0., 4., 8.] {
            for d in [-1., 1.] {
                s.rod(
                    OAK,
                    Vec3::new(x, v + h - 0.1, 4. * d),
                    Vec3::new(x, v + h + 3.5, 0.),
                    0.14,
                );
            }
        }
        s.rod(
            OAK,
            Vec3::new(-11., v + h + 3.5, 0.),
            Vec3::new(11., v + h + 3.5, 0.),
            0.14,
        );
        for i in 0..6 {
            let p = Vec2::new(-8. + 3.2 * i as f32, 2. * odd(i) - 1.);
            s.boulder(tone(roof, -6), p, v - 0.1, 0.5);
        }
        bush(s, Vec2::new(-6., 0.), v, 3.4, 2);
    } else {
        s.block(wall, [0., 0., l, w], v, v + h);
        s.ridged(roof, [0., 0., l + 0.6, w + 1.2], v + h - 0.1, 3.7);
    }
    // The front. It's a wall that's gone up to a point and then thought of a bell.
    s.block(wall, [11.4, 0., 0.9, w + 0.8], v, v + h + 0.4);
    for k in 0..5 {
        let u = w + 0.8 - 1.5 * (k as f32 + 0.5);
        let a = v + h + 0.3 + 0.8 * k as f32;
        s.block(wall, [11.4, 0., 0.9, u], a, a + 0.9);
    }
    for d in [-1., 1.] {
        s.block(wall, [11.4, 0.9 * d, 0.9, 0.5], v + h + 4., v + h + 6.4);
    }
    s.ridged(roof, [11.4, 0., 1.5, 2.9], v + h + 6.3, 0.9);
    s.post(
        [156, 122, 62],
        Vec2::new(11.4, 0.),
        &[(0.5, v + h + 4.9), (0.36, v + h + 5.5), (0.1, v + h + 5.8)],
        9,
    );
    s.rod(
        OAK,
        Vec3::new(11.4, v + h + 7., 0.),
        Vec3::new(11.4, v + h + 8.9, 0.),
        0.1,
    );
    s.rod(
        OAK,
        Vec3::new(11.4, v + h + 8.2, -0.6),
        Vec3::new(11.4, v + h + 8.2, 0.6),
        0.1,
    );
    s.light(DARK, Vec3::new(11.9, v, 0.), Vec2::X, [2., 3.4], true);
    s.light(
        DARK,
        Vec3::new(11.9, v + h - 0.6, 0.),
        Vec2::X,
        [1., 1.5],
        true,
    );
    for x in [-8., -4., 0., 4., 8.] {
        for d in [-1., 1.] {
            if !empty || d < 0. {
                s.light(
                    DARK,
                    Vec3::new(x, v + 2., 4.26 * d),
                    Vec2::new(0., d),
                    [1.1, 2.6],
                    true,
                );
                s.block(wall, [x + 2., 4.5 * d, 0.7, 0.8], y - 0.6, v + 4.6);
            }
        }
    }
    captain(s, high(Vec2::new(-40., 24.)));
    // The mission's house, with a long porch to be hot on.
    shed(
        s,
        [[232, 206, 156], [176, 92, 68]],
        [-44., -14., 24., 9.],
        y,
        6.2,
    );
    for k in 0..7 {
        let x = -54.5 + 3.5 * k as f32;
        s.rod(
            WHITE,
            Vec3::new(x, y - 0.4, -7.),
            Vec3::new(x, y + 3.2, -7.),
            0.13,
        );
    }
    s.block([176, 92, 68], [-44., -8., 24.6, 3.4], y + 3.1, y + 3.35);
    for i in 0..s.steps(28, 20, 9) {
        let p = Vec2::new(-98. + 196. * odd(i), -72. + 102. * odd(i + 30));
        if wet(p) < -14. && (p.x.abs() > 20. || p.y < -14.) && (p.x + 44.).abs() > 16. {
            palm(s, p, high(p), 8. + 4. * odd(i + 8));
        }
    }
    // One big cheese tree. There isn't any cheese.
    let p = Vec2::new(44., -28.);
    s.taper(
        [176, 162, 146],
        [p.x, p.y, 7., 5.],
        high(p) - 1.,
        high(p) + 7.,
        [2.4, 2.2],
    );
    for k in 0..6 {
        bush(
            s,
            p + Vec2::from_angle(k as f32) * 3.,
            high(p) + 7. + (k % 3) as f32,
            6.,
            k,
        );
    }
    for i in 0..5 {
        pirogue(
            s,
            Vec2::new(-70. + 34. * i as f32, 46. + 3. * odd(i)),
            1.3 + 0.4 * odd(i),
            LOW + 0.2,
            i,
        );
    }
    match phase {
        "new" => {
            for i in 0..18 {
                let p = Vec2::new(
                    16. + 1.7 * (i % 9) as f32,
                    -3. + 5. * (i / 9) as f32 + odd(i),
                );
                folk(s, &[(p.x, p.y)], high(p));
            }
        }
        "empty" => folk(s, &[(18., 12.), (20., 13.)], y),
        _ => folk(
            s,
            &[(17., -2.), (18., 2.), (16., 4.), (4., 14.), (-3., 16.)],
            y,
        ),
    }
}

/// The captain. He's under there, and he's standing up.
fn captain(s: &mut Site, y: f32) {
    let (x, z) = (-40., 24.);
    s.block([212, 200, 182], [x, z, 5., 4.], y - 0.6, y + 0.66);
    s.taper(WHITE, [x, z, 2.6, 2.6], y + 0.6, y + 4.8, [0.2, 0.2]);
    s.patch(
        [92, 96, 102],
        Vec3::new(x, y, z + 1.32),
        Vec2::Y,
        [-0.5, 0.5],
        [0.8, 1.5],
    );
}

/// Sarpan, the big one of the Madeleines. The cove's at `+z`, and it's got its own bath.
pub(super) fn sarpan(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let bath = Vec2::new(4., 46.);
    let edge = |p: Vec2| {
        let q = p - Vec2::new(0., -10.);
        let a = q.y.atan2(q.x);
        let r = 78. + 7. * (2. * a + 0.6).sin() + 5. * (5. * a).sin() + 2.4 * (13. * a).sin();
        // There's a bite out, and that's where you land.
        let bite = ease(25., 8., (p - Vec2::new(4., 62.)).length()) * 30.;
        r - q.length() - bite
    };
    let high = |p: Vec2| {
        let d = edge(p);
        let top = 21. - 0.17 * (p.y + 30.) + 1.2 * slow(p, 0.06);
        let dip = ease(36., 14., (p - Vec2::new(4., 50.)).length());
        let cliff = ease(0., 5., d) * 0.62 + ease(7., 12., d) * 0.38;
        let pool = 2.2 * ease(9., 6., ((p - bath) / Vec2::new(1.5, 0.75)).length());
        LOW + (top * cliff * (1. - dip) + 3.4 * ease(0., 4., d) * dip - pool).max(0.)
    };
    ground(s, [112., 104.], [140, 130], high, |p, y, steep| {
        if y < LOW + 0.15 {
            return mix([56, 116, 142], [132, 192, 196], ease(-9., 0., edge(p)));
        }
        if ((p - bath) / Vec2::new(1.5, 0.75)).length() < 7.6 {
            return [86, 172, 172];
        }
        if steep > 0.7 {
            // It was a volcano's, this. It's gone in columns.
            let k = (1.1 * p.x).sin() + (0.9 * p.y).sin();
            return mix([72, 62, 58], [126, 102, 86], 0.5 + 0.4 * k);
        }
        mix([192, 156, 96], [166, 146, 92], 0.5 + 0.8 * slow(p, 0.08))
    });
    for (i, (x, z)) in [
        (-34., -18.),
        (-12., -40.),
        (26., -34.),
        (44., -12.),
        (-46., 8.),
        (6., -10.),
    ]
    .into_iter()
    .enumerate()
    {
        // Baobabs, but the wind's sat on them.
        let p = Vec2::new(x, z);
        let y = high(p);
        s.post(
            [152, 136, 126],
            p,
            &[(1.5, y - 0.5), (1.3, y + 1.3), (0.5, y + 1.9)],
            9,
        );
        for k in 0..6 {
            let a = Vec2::from_angle(1.05 * k as f32 + i as f32);
            let tip = p + a * (3. + odd(i + k));
            s.rod(
                [152, 136, 126],
                Vec3::new(p.x, y + 1.4, p.y),
                Vec3::new(tip.x, y + 1.9 + 0.5 * odd(k), tip.y),
                0.32,
            );
            s.boulder([112, 142, 76], tip, y + 1.4, 0.9);
        }
    }
    // Somebody had a house up here, and nobody remembers who.
    let h = Vec2::new(-26., 22.);
    s.rooms_left(
        [132, 112, 96],
        [h.x, h.y, 7., 5.],
        [2, 1],
        0.7,
        [high(h) - 0.8, 2.],
    );
    for i in 0..s.steps(60, 34, 0) {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * (60. + 26. * odd(i)) + Vec2::new(0., -10.);
        let y = LOW + 13. + 11. * odd(i + 40);
        let v = Vec2::from_angle(a + 1.6);
        for d in [-1., 1.] {
            let side = v.perp() * d;
            s.rod(
                [246, 246, 242],
                Vec3::new(p.x, y, p.y),
                Vec3::new(p.x + side.x, y + 0.5, p.y + side.y),
                0.12,
            );
        }
        // And a tail as long as the rest of it. It's for showing off.
        s.rod(
            [246, 246, 242],
            Vec3::new(p.x, y, p.y),
            Vec3::new(p.x - 1.9 * v.x, y - 0.3, p.y - 1.9 * v.y),
            0.07,
        );
    }
    let land = |x: f32, z: f32| high(Vec2::new(x, z));
    match phase {
        "names" => {
            dhowish(s, Vec2::new(44., 84.), LOW);
            s.block(
                [112, 92, 78],
                [-16., 50., 3.4, 1.6],
                land(-16., 50.) - 1.,
                land(-16., 50.) + 2.4,
            );
            if s.near() {
                for k in 0..5 {
                    let x = -17.2 + 0.55 * k as f32;
                    let y = land(-16., 50.) + 1.1;
                    s.rod(
                        WHITE,
                        Vec3::new(x, y, 50.84),
                        Vec3::new(x + 0.2, y + 0.7, 50.84),
                        0.05,
                    );
                }
            }
            folk(s, &[(-16., 53.), (-13., 54.)], land(-16., 53.));
        }
        "swim" => {
            canoe(s, Vec2::new(14., 72.), 1.2, LOW + 0.1);
            s.boulder(
                [236, 196, 162],
                bath + Vec2::new(-3., 0.),
                land(bath.x, bath.y) - 0.1,
                0.42,
            );
            folk(s, &[(-10., 46.), (19., 46.)], land(-10., 46.));
        }
        _ => {
            pirogue(s, Vec2::new(12., 76.), 1.3, LOW + 0.1, 1);
            folk(
                s,
                &[(-10., 44.), (-12., 42.), (-9., 41.), (20., 42.)],
                land(-10., 43.),
            );
            folk(s, &[(-14., 8.), (-12., 6.)], land(-13., 7.));
        }
    }
}

/// A caravel, more or less. They'd come a long way to write on a rock.
fn dhowish(s: &mut Site, p: Vec2, lo: f32) {
    s.placed(p, 0.3, |s| {
        let side = [
            (-8., 2.),
            (-3., 2.6),
            (5., 2.2),
            (9., 0.),
            (5., -2.2),
            (-3., -2.6),
            (-8., -2.),
        ];
        s.polygon(OAK, &side.map(Vec2::from), lo - 0.4, lo + 2.2);
        s.block(OAK, [-6.4, 0., 3.6, 4.], lo + 2.1, lo + 3.8);
        for (x, h) in [(-5., 9.), (1.6, 12.)] {
            s.rod(
                OAK,
                Vec3::new(x, lo + 1., 0.),
                Vec3::new(x, lo + h, 0.),
                0.2,
            );
            for k in 0..5 {
                let t = k as f32;
                s.block(
                    [240, 232, 212],
                    [x - 1. + 0.4 * t, 0.3, 6.4 - 1.2 * t, 0.16],
                    lo + 3.4 + 0.15 * (h - 3.) * t,
                    lo + 3.45 + 0.15 * (h - 3.) * (t + 1.),
                );
            }
        }
    });
}

/// Podor's fort, at the top of Senegal. It's a square stood on its corner, and the river's at `+z`.
pub(super) fn podor(s: &mut Site) {
    let phase = s.phase.unwrap_or("new");
    let wet = |p: Vec2| p.y - 66. - 2. * (0.04 * p.x).sin();
    let high = |p: Vec2| LOW + 3. * ease(3., -7., wet(p)) + 0.2 * slow(p, 0.06);
    ground(s, [112., 96.], [92, 78], high, |p, y, _| {
        if y < LOW + 0.5 {
            return RIVER;
        }
        mix([226, 196, 152], [206, 172, 126], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 3.;
    let wall: Colour = match phase {
        "boats" => [222, 192, 142],
        _ => [232, 196, 136],
    };
    s.placed(Vec2::ZERO, 0.125 * TAU, |s| {
        for (x, z, l, w) in [
            (0., -25., 44., 1.2),
            (0., 25., 44., 1.2),
            (-25., 0., 1.2, 44.),
            (25., 0., 1.2, 44.),
        ] {
            // A gap at the front for the door.
            s.block(wall, [x, z, l, w], y - 1., y + 4.6);
            s.block(tone(wall, 12), [x, z, l + 0.2, w + 0.3], y + 4.5, y + 4.85);
        }
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let p = Vec2::new(25. * a, 25. * b);
            s.post(wall, p, &[(5.2, y - 1.), (4.9, y + 5.4)], 14);
            s.post(tone(wall, 12), p, &[(5.2, y + 5.3), (5.2, y + 5.7)], 14);
            if s.near() {
                for k in 0..6 {
                    let out = Vec2::from_angle(b.atan2(a) + 0.5 * (k as f32 - 2.5));
                    let q = p + out * 5.06;
                    s.patch(DARK, Vec3::new(q.x, y, q.y), out, [-0.12, 0.12], [2.6, 3.7]);
                }
            }
        }
        // Three houses round the yard, all looking at each other.
        s.placed(Vec2::new(0., -15.), 0., |s| barrack(s, wall, 30., y));
        for d in [-1., 1.] {
            s.placed(Vec2::new(15.5 * d, 4.), 0.25 * TAU * d, |s| {
                barrack(s, wall, 20., y)
            });
        }
    });
    gate(s, wall, y);
    // The quay, in steps, so it doesn't matter how high the river is today.
    for k in 0..4 {
        s.block(
            [186, 172, 152],
            [0., 66. + 1.3 * k as f32, 150., 1.4],
            LOW - 0.6,
            y + 0.66 - 0.72 * k as f32,
        );
    }
    let busy = phase != "new";
    if busy {
        for (i, x) in [-78., -50., 50., 78.].into_iter().enumerate() {
            let c: Colour = [
                [226, 186, 126],
                [206, 152, 112],
                [232, 212, 172],
                [196, 146, 102],
            ][i];
            shed(s, [c, [172, 96, 72]], [x, 46., 23., 12.], y, 7.);
            s.block(WHITE, [x, 52.8, 22., 1.6], y + 3.5, y + 3.7);
        }
    } else {
        for (i, x) in [-74., -62., -50., 54., 66., 78.].into_iter().enumerate() {
            hut(s, Vec2::new(x, 40. + 8. * odd(i)), y, 2.8);
        }
    }
    if phase == "boats" {
        steamer(s, Vec2::new(-22., 80.), LOW);
        for i in 0..6 {
            pirogue(
                s,
                Vec2::new(14. + 13. * i as f32, 77. + 3. * odd(i)),
                0.1,
                LOW + 0.1,
                i,
            );
        }
        for i in 0..22 {
            // It's gum. It isn't for chewing, it's for licking on envelopes.
            let p = Vec2::new(-40. + 3.6 * i as f32, 59. + 3. * odd(i));
            s.boulder([206, 156, 92], p, y - 0.1, 0.6);
        }
    }
    for i in 0..18 {
        let p = Vec2::new(-62. + 7.4 * i as f32, 50. + 11. * odd(i + 5));
        if p.x.abs() < 36. || p.y > 56. {
            folk(s, &[(p.x, p.y)], y);
        }
    }
    s.rod(
        OAK,
        Vec3::new(0., y - 0.3, 6.),
        Vec3::new(0., y + 13., 6.),
        0.13,
    );
    let flag: [Colour; 3] = if phase == "mended" {
        [[36, 142, 82], [246, 212, 72], [206, 52, 52]]
    } else {
        [[52, 72, 142], [242, 242, 238], [206, 52, 52]]
    };
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        Vec3::new(0., y + 12.9, 6.),
        3.0,
        1.9,
        0.14,
        timefly_landmarks_kit::flags::Pattern::VerticalStripes(flag.to_vec()),
    ));
    for i in 0..s.steps(20, 14, 6) {
        let p = Vec2::new(-100. + 200. * odd(i), -48. - 36. * odd(i + 30));
        thorn(s, p, high(p), 5. + 2. * odd(i + 5));
    }
}

/// A long white room for soldiers, with arches along `+z`.
fn barrack(s: &mut Site, wall: Colour, l: f32, y: f32) {
    s.block(tone(wall, 10), [0., -1.4, l, 6.], y - 1., y + 5.4);
    s.block(tone(wall, 16), [0., -0.6, l + 0.8, 9.], y + 5.3, y + 5.8);
    let n = (l / 3.4) as usize;
    for k in 0..n {
        let x = l * ((k as f32 + 0.5) / n as f32 - 0.5);
        s.block(tone(wall, 10), [x - 1.5, 3., 0.8, 0.8], y - 0.6, y + 5.4);
        if s.near() {
            s.light(
                [92, 112, 132],
                Vec3::new(x, y, 1.64),
                Vec2::Y,
                [1.2, 3.],
                false,
            );
        }
    }
}

/// The way in.
fn gate(s: &mut Site, wall: Colour, y: f32) {
    s.placed(Vec2::new(-17.7, 17.7), -0.125 * TAU, |s| {
        s.block(tone(wall, 14), [0., 0.2, 7.4, 2.2], y - 1., y + 6.4);
        s.light(
            [112, 76, 52],
            Vec3::new(0., y, 1.34),
            Vec2::Y,
            [3., 4.4],
            false,
        );
    });
}

/// A river steamer, which is a house that's gone for a float.
fn steamer(s: &mut Site, p: Vec2, lo: f32) {
    s.placed(p, 0., |s| {
        let side = [
            (-14., 0.),
            (-11., 2.8),
            (9., 2.8),
            (15., 0.),
            (9., -2.8),
            (-11., -2.8),
        ];
        s.polygon([62, 66, 72], &side.map(Vec2::from), lo - 0.4, lo + 1.5);
        s.block(WHITE, [-2., 0., 18., 4.4], lo + 1.4, lo + 4.);
        s.block([206, 196, 176], [-2., 0., 20., 5.4], lo + 3.9, lo + 4.2);
        s.post(
            [52, 50, 50],
            Vec2::new(1., 0.),
            &[(0.8, lo + 4.), (0.7, lo + 9.)],
            10,
        );
        for k in 0..3 {
            let t = k as f32;
            s.boulder(
                [142, 140, 140],
                Vec2::new(0. - 2. * t, 0.),
                lo + 8.6 + 1.3 * t,
                1. + 0.4 * t,
            );
        }
    });
}
