//! Passenger halls, platform canopies and train sheds. +Z faces the forecourt.
use super::*;
const COPPER: Colour = [76, 121, 111];
const OCHRE: Colour = [196, 145, 83];

fn tracks(s: &mut Site, [x, z, w, d]: [f32; 4], n: usize) {
    s.block([98, 94, 86], [x, z, w, d], 0., 0.65);
    for i in 0..n {
        let p = w / n as f32;
        let a = x - w * 0.5 + p * (i as f32 + 0.5);
        s.block(STONE, [a - p * 0.27, z, p * 0.46, d], 0.65, 1.45);
        if s.near() {
            for dx in [-0.78, 0.78] {
                s.block(DARK, [a + p * 0.22 + dx, z, 0.23, d], 0.65, 0.92);
            }
        }
    }
}
fn shed(s: &mut Site, [x, z, w, d]: [f32; 4], h: f32, rise: f32, n: usize) {
    tracks(s, [x, z, w, d], n);
    let roof = |u: f32, v: f32| {
        Vec3::new(
            x - w * 0.5 * (PI * u).cos(),
            h + rise * (PI * u).sin(),
            z + d * (v - 0.5),
        )
    };
    let k = s.steps(20, 12, 6);
    s.shell([121, 160, 168], k, 4, roof);
    let bays = s.steps(14, 7, 3);
    for j in 0..=bays {
        let v = j as f32 / bays as f32;
        for i in 0..k {
            s.rod(
                DARK,
                roof(i as f32 / k as f32, v),
                roof((i + 1) as f32 / k as f32, v),
                0.48,
            );
        }
        for t in [0., 1.] {
            let p = roof(t, v);
            s.beam(DARK, p.with_y(0.), p, 0.62);
        }
    }
}
fn arcade(s: &mut Site, [x, z, w]: [f32; 3], base: f32, h: f32, n: usize) {
    let p = w / n as f32;
    for i in 0..n {
        let a = x - w * 0.5 + p * (0.5 + i as f32);
        s.block(GLASS, [a, z, p * 0.7, 0.45], base, base + h * 0.72);
        s.taper(
            GLASS,
            [a, z, p * 0.7, 0.45],
            base + h * 0.72,
            base + h,
            [p * 0.3, 0.45],
        );
        if s.full() {
            s.block(PALE, [a, z + 0.23, 0.24, 0.2], base, base + h * 0.96);
        }
    }
}
pub(super) fn mumbai_terminus(s: &mut Site) {
    for x in [-38., 0., 38.] {
        shed(s, [x, -41., 37., 120.], 10., 6., 4);
    }
    s.block([170, 131, 91], [0., 29., 146., 22.], 0., 22.);
    s.taper(TILE, [0., 29., 148., 24.], 22., 31., [137., 2.]);
    for y in [1., 9., 16.] {
        arcade(s, [0., 40., 138.], y, 5.6, 30);
    }
    for x in [-68., -39., 0., 39., 68.] {
        let h = if x == 0. { 33. } else { 25. };
        s.block(OCHRE, [x, 42., 18., 19.], 0., h);
        s.taper(PALE, [x, 42., 19., 20.], h, h + 7., [0.3, 19.]);
        arcade(s, [x, 51.6, 14.], 4., 16., 3);
        for dx in [-8., 8.] {
            s.roundel(PALE, [x + dx, 51.], &[(1.5, 0.), (1.5, h), (2., h + 2.)]);
            s.roundel(TILE, [x + dx, 51.], &[(2., h + 2.), (0., h + 10.)]);
        }
    }
    s.turn(PALE, [0., 37.], &[(11., 26.), (11., 43.), (13., 44.)]);
    s.dome_on(TILE, [0., 37.], 44., 13., 12.);
    s.roundel(castles::GOLD, [0., 37.], &[(2., 55.), (1., 59.), (0., 61.)]);
}
pub(super) fn liege_guillemins(s: &mut Site) {
    tracks(s, [0., 0., 98., 210.], 9);
    // Ribs fan out into two projecting canopies above the public stairs.
    let arch = |u: f32, v: f32| {
        let a = (u - 0.5) * 2.;
        let b = (v - 0.5) * 2.;
        Vec3::new(
            a * (76. + 18. * b * b),
            10. + 30. * (1. - a * a) + 12. * b * b,
            b * (98. - 24. * a * a),
        )
    };
    let n = s.steps(24, 16, 8);
    s.shell([134, 174, 186], n, 12, arch);
    let count = s.steps(24, 16, 8);
    for i in 0..=count {
        let v = i as f32 / count as f32;
        for j in 0..n {
            s.rod(
                WHITE,
                arch(j as f32 / n as f32, v),
                arch((j + 1) as f32 / n as f32, v),
                0.94,
            );
        }
        for u in [0., 1.] {
            let p = arch(u, v);
            s.beam(WHITE, p, (p * 0.79).with_y(0.), 1.);
        }
    }
    for z in [-47., 47.] {
        s.block(WHITE, [0., z, 130., 10.], 7., 9.);
    }
    for x in [-60., 60.] {
        s.stairs([x, 63., 19., 38.], 0., 9.);
    }
}
pub(super) fn clock(s: &mut Site, x: f32, z: f32, y: f32, r: f32) {
    let p = Vec3::new(x, y, z);
    let rim: Vec<_> = (0..24)
        .map(|i| p + (radial(i, 24) * r).extend(0.))
        .collect();
    face(s.m.part(WHITE), &rim, Vec3::Z);
    for d in [Vec3::new(0.2, 0.8, 0.05), Vec3::new(-0.5, 0.2, 0.05)] {
        s.rod(DARK, p + Vec3::Z * 0.08, p + d * r, r * 0.065);
    }
}
pub(super) fn grand_central(s: &mut Site) {
    super::grand_central::body(s);
    arcade(s, [0., 51., 62.], 10., 19., 3);
    s.colonnade(WHITE, [0., 52., 62.], 8., 31., 3, 2.8);
    s.block(WHITE, [0., 51., 97., 5.], 30., 32.);
    // Up close the three middle doors stand open into the waiting room.
    let bay = 87. / 13.;
    for i in 0..13 {
        if !(s.near() && (5..=7).contains(&i)) {
            arcade(s, [bay * (i as f32 - 6.), 51., bay], 1., 6., 1);
        }
    }
    for sign in [-1., 1.] {
        s.block(PALE, [40. * sign, 47., 16., 11.], 0., 36.);
        s.block(STONE, [53. * sign, 0., 9., 105.], 7., 8.);
        for z in -3..=3 {
            s.block(STONE, [53. * sign, z as f32 * 16., 6., 2.], 0., 7.);
        }
        s.taper(STONE, [sign * 6., 51., 9., 4.], 32., 39., [2., 1.]);
    }
    s.block(PALE, [0., 50., 8., 5.], 30., 37.);
    clock(s, 0., 53., 34., 2.8);
    s.roundel(STONE, [0., 51.], &[(2., 36.), (1., 42.), (0., 44.)]);
}
pub(super) fn antwerpen_centraal(s: &mut Site) {
    shed(s, [0., -26., 66., 184.], 13., 30., 6);
    s.block([168, 139, 103], [0., 91., 78., 49.], 0., 29.);
    s.taper(TILE, [0., 90., 81., 52.], 29., 40., [62., 20.]);
    s.turn(STONE, [0., 91.], &[(18., 30.), (18., 42.), (21., 44.)]);
    s.dome_on(TILE, [0., 91.], 44., 21., 21.);
    s.roundel(COPPER, [0., 91.], &[(4., 64.), (3., 70.), (0., 75.)]);
    arcade(s, [0., 115.6, 62.], 2., 21., 7);
    for x in [-35., -14., 14., 35.] {
        s.block(PALE, [x, 114., 8., 8.], 0., 35.);
        s.roundel(TILE, [x, 114.], &[(5., 35.), (4., 41.), (0., 49.)]);
    }
    s.taper(PALE, [0., 113., 26., 7.], 26., 36., [1., 7.]);
    clock(s, 0., 117., 29., 2.4);
}
pub(super) fn kanazawa(s: &mut Site) {
    s.block(STONE, [0., -39., 136., 48.], 0., 19.);
    s.block(GLASS, [0., -39., 137., 49.], 9., 16.);
    if s.phase.is_some() {
        return;
    }
    let arch =
        |u: f32, v: f32| Vec3::new(104. * (u - 0.5), 10. + 19. * (PI * u).sin(), -16. + 52. * v);
    s.shell([112, 162, 178], 20, 4, arch);
    for i in 0..=20 {
        let u = i as f32 / 20.;
        s.rod(WHITE, arch(u, 0.), arch(u, 1.), 0.35);
        for j in 0..7 {
            let v = j as f32 / 6.;
            if i < 20 {
                s.rod(WHITE, arch(u, v), arch(u + 0.05, v), 0.38);
            }
        }
    }
    for side in [-1., 1.] {
        for i in 0..6 {
            s.beam(
                WHITE,
                Vec3::new(52. * side, 0., 10. * i as f32 - 15.),
                Vec3::new(52. * side, 10., 10. * i as f32 - 15.),
                0.55,
            );
        }
        let c = Vec2::new(side * 7., 50.);
        for i in 0..20 {
            let r = radial(i, 20) * 3.;
            s.beam(
                RED,
                point(c + r, 0.),
                point(c + Vec2::from_angle(2.3 * side).rotate(r), 13.),
                0.34,
            );
        }
    }
    for j in 0..4 {
        s.shell(BRICK, 16, 1, |u, v| {
            Vec3::new(
                26. * (u - 0.5),
                13. + j as f32 * 0.75 + 7. * (u - 0.5).powi(2),
                46. + 8. * v,
            )
        });
    }
}
pub(super) fn st_pancras(s: &mut Site) {
    use super::st_pancras as shed_room;
    let (north, south) = (shed_room::NORTH_Z, 84.);
    let span = 2. * shed_room::HALF_M;
    let (spring, rise) = (shed_room::SPRING_M, shed_room::RISE_M);
    shed(
        s,
        [0., (north + south) * 0.5, span, south - north],
        spring,
        rise,
        7,
    );
    shed_room::enclose(s);
    shed_room::fittings(s);
    if s.phase.is_none() {
        tracks(s, [0., -177., 72., 86.], 7);
        s.block(METAL, [0., -174., 72., 82.], 8., 9.);
        s.colonnade(DARK, [0., -207., 70.], 0., 8., 7, 1.);
    }
    for x in [-54., -18., 18., 54.] {
        let z = 93. - x * x * 0.004;
        s.block(BRICK, [x, z, 36., 25.], 0., 28.);
        s.taper(TILE, [x, z, 37., 26.], 28., 39., [31., 3.]);
        for y in [2., 11., 20.] {
            arcade(s, [x, z + 12.5, 34.], y, 6., 7);
        }
        for dx in [-13., 12.] {
            s.block(BRICK, [x + dx, z, 2., 5.], 30., 42.);
        }
    }
    s.block(RED, [54., 87., 14., 14.], 0., 55.);
    s.taper(TILE, [54., 87., 15., 15.], 55., 82., [0.4, 0.4]);
    clock(s, 54., 94.3, 47., 4.);
}
pub(super) fn helsinki(s: &mut Site) {
    for x in [-27., 0., 27.] {
        shed(s, [x, -33., 26., 127.], 7., 4., 3);
    }
    s.block([154, 111, 92], [0., 59., 120., 52.], 0., 19.);
    arcade(s, [0., 85., 117.], 4., 12., 19);
    s.block(BRICK, [0., 83., 34., 14.], 0., 29.);
    arcade(s, [0., 90., 31.], 1., 25., 1);
    for x in [-14., -10., 10., 14.] {
        s.taper(STONE, [x, 92., 3., 4.], 0., 8., [2.6, 3.]);
        s.roundel(STONE, [x, 92.], &[(1.3, 8.), (1.1, 10.)]);
        s.dome_on(WHITE, [x, 94.], 7., 1.45, 1.65);
    }
    s.block(BRICK, [42., 73., 14., 14.], 0., 39.);
    s.block(COPPER, [42., 73., 14.6, 14.6], 39., 45.);
    s.taper(COPPER, [42., 73., 16., 16.], 45., 49., [9., 9.]);
    clock(s, 42., 80.5, 35., 3.4);
}
pub(super) fn flinders_street(s: &mut Site) {
    tracks(s, [0., -18., 254., 70.], 10);
    for z in [-43., -23., -3.] {
        s.block(METAL, [0., z, 250., 14.], 7., 8.);
        s.colonnade(DARK, [0., z, 240.], 0., 7., 16, 0.7);
    }
    s.block(OCHRE, [0., 31., 252., 25.], 0., 22.);
    for y in [3., 11.] {
        arcade(s, [0., 43.5, 250.], y, 7., 44);
    }
    s.taper(RED, [0., 31., 254., 26.], 22., 29., [235., 2.]);
    s.block(OCHRE, [-96., 32., 14., 19.], 0., 37.);
    clock(s, -96., 42., 32., 3.2);
    s.taper(COPPER, [-96., 32., 16., 21.], 37., 48., [2., 3.]);
    s.turn(OCHRE, [111., 32.], &[(17., 0.), (17., 27.), (18., 29.)]);
    s.dome_on(COPPER, [111., 32.], 29., 18., 15.);
    s.roundel(COPPER, [111., 32.], &[(3., 43.), (2., 49.), (0., 53.)]);
    s.block(DARK, [111., 47., 24., 6.], 0., 14.);
    for j in -4..=4 {
        clock(s, 111. + j as f32 * 2.55, 50.3, 13., 1.05);
    }
}
pub(super) fn dunedin(s: &mut Site) {
    tracks(s, [0., -16., 129., 19.], 2);
    s.block(TILE, [0., 5., 124., 19.], 0., 12.);
    s.taper(DARK, [0., 5., 126., 20.], 12., 19., [119., 1.]);
    for y in [1., 7.] {
        arcade(s, [0., 14.6, 120.], y, 4., 26);
    }
    for i in 0..6 {
        let y = 1. + i as f32 * 2.;
        s.block(PALE, [0., 15., 122., 0.4], y, y + 0.36);
    }
    for x in [-55., -31., 0., 31., 55.] {
        s.block(STONE, [x, 13., 12., 9.], 0., 14.);
        s.taper(PALE, [x, 13., 13., 10.], 14., 21., [0.6, 10.]);
        arcade(s, [x, 17.6, 11.], 2., 11., 3);
    }
    s.block(TILE, [20., 13., 8., 9.], 0., 25.);
    s.taper(DARK, [20., 13., 9., 10.], 25., 37., [0.4, 0.4]);
    clock(s, 20., 17.8, 21., 2.);
    for x in [-40., -20., 20., 40.] {
        s.block(GRASS, [x, 27., 16., 10.], 0., 0.75);
        s.roundel([195, 62, 87], [x, 27.], &[(4., 0.75), (4., 1.1)]);
    }
}
pub(super) fn luz(s: &mut Site) {
    shed(s, [0., -10., 43., 187.], 10., 15., 4);
    s.block(OCHRE, [-35., 0., 25., 185.], 0., 18.);
    s.taper(RED, [-35., 0., 26., 186.], 18., 24., [2., 175.]);
    for i in -15..=15 {
        let z = i as f32 * 5.8;
        for y in [2., 10.] {
            s.block(GLASS, [-47.5, z, 0.6, 3.3], y, y + 5.);
        }
    }
    for z in [-82., 82.] {
        s.block(BRICK, [-35., z, 29., 21.], 0., 23.);
        s.taper(TILE, [-35., z, 30., 22.], 23., 34., [8., 7.]);
    }
    s.block(BRICK, [-36., 14., 12., 12.], 0., 47.);
    s.block(PALE, [-36., 14., 13., 13.], 37., 46.);
    s.taper(TILE, [-36., 14., 14., 14.], 47., 60., [2., 2.]);
    clock(s, -36., 21., 41., 3.8);
}
pub(super) fn retiro_mitre(s: &mut Site) {
    for x in [-25., 25.] {
        shed(s, [x, -25., 49., 210.], 11., 17., 4);
    }
    s.block([187, 156, 124], [0., 103., 115., 47.], 0., 25.);
    s.taper(TILE, [0., 103., 115., 49.], 25., 34., [90., 5.]);
    for x in [-48., 0., 48.] {
        let w = if x == 0. { 38. } else { 21. };
        s.block(PALE, [x, 118., w, 24.], 0., 31.);
        s.taper(COPPER, [x, 118., w + 1., 25.], 31., 40., [w - 6., 14.]);
        arcade(s, [x, 130., w], 2., 23., 3);
        s.colonnade(WHITE, [x, 131., w], 0., 28., 3, 1.4);
    }
    for x in [-29., 29.] {
        arcade(s, [x, 126.6, 18.], 2., 16., 4);
    }
}
pub(super) fn haydarpasa(s: &mut Site) {
    let damaged = s.phase == Some("damaged");
    let fire = s.phase == Some("fire");
    s.block(STONE, [0., 34., 111., 21.], 0., 26.);
    if !damaged && !fire {
        s.taper(TILE, [0., 34., 113., 23.], 26., 37., [105., 2.]);
    } else if damaged {
        // 1917 WWI munitions explosion: partial roof loss & charred central shell.
        s.block(DARK, [0., 34., 106., 19.], 26., 27.5);
        s.taper(TILE, [-32., 34., 36., 22.], 26., 34., [26., 2.]);
    } else {
        // 2010 roof fire: intact masonry walls with exposed burned roof trusses.
        s.block(DARK, [0., 34., 109., 21.], 26., 27.2);
        if s.near() {
            for i in -4..=4 {
                let x = i as f32 * 11.;
                s.beam(DARK, Vec3::new(x, 26., 24.), Vec3::new(x, 30., 34.), 0.35);
                s.beam(DARK, Vec3::new(x, 26., 44.), Vec3::new(x, 30., 34.), 0.35);
            }
        }
    }
    for y in [1., 11., 19.] {
        arcade(s, [0., 44.5, 96.], y, 6., 19);
    }
    for side in [-1., 1.] {
        let x = side * 49.;
        s.block(PALE, [x, -6., 16., 99.], 0., 26.);
        if !damaged && !fire {
            s.taper(TILE, [x, -6., 17., 100.], 26., 39., [1., 90.]);
        } else if !damaged || side < 0. {
            s.block(DARK, [x, -6., 15., 96.], 26., 27.2);
        }
        for j in 0..14 {
            s.block(GLASS, [x, -50. + 6. * j as f32, 16.3, 2.2], 7., 21.);
        }
        s.turn(PALE, [x, 41.], &[(9., 0.), (9., 29.), (10., 31.)]);
        if !damaged || side < 0. {
            s.turn(
                TILE,
                [x, 41.],
                &[(11., 31.), (8., 36.), (1., 52.), (0., 56.)],
            );
        }
    }
    s.taper(PALE, [0., 41., 27., 9.], 26., 40., [0.6, 9.]);
    clock(s, 0., 46., 31., 2.1);
}
pub(super) fn marrakesh(s: &mut Site) {
    tracks(s, [0., -31., 75., 89.], 7);
    for x in [-27., 0., 27.] {
        s.colonnade(STONE, [x, -25., 19.], 0., 6., 2, 1.);
        s.block(PALE, [x, -25., 21., 82.], 6., 7.);
    }
    let clay = [189, 107, 77];
    s.block(clay, [0., 32., 100., 36.], 0., 15.);
    s.block(clay, [0., 49., 37., 9.], 0., 26.);
    s.block(PALE, [0., 54., 34., 2.], 0., 24.);
    arcade(s, [0., 55., 43.], 1., 22., 1);
    for i in -6..=6 {
        let x = i as f32 * 2.1;
        let h = 21. - 0.04 * x * x;
        s.rod(OCHRE, Vec3::new(x, 1., 55.42), Vec3::new(x, h, 55.42), 0.27);
    }
    for x in [-34., 34.] {
        arcade(s, [x, 50., 27.], 1., 12., 5);
    }
    s.block(STONE, [0., 63., 110., 18.], 0., 0.65);
}
pub(super) fn la_union(s: &mut Site) {
    for x in [-73., 73.] {
        s.block(WHITE, [x, -2., 20., 118.], 0., 10.);
        s.taper(RED, [x, -2., 22., 120.], 10., 15., [1., 107.]);
        s.block(WHITE, [x * 0.7, 49., 60., 19.], 0., 10.);
        s.taper(RED, [x * 0.7, 49., 63., 21.], 10., 15., [52., 1.]);
        arcade(s, [x * 0.7, 58.6, 57.], 1., 7., 9);
        for i in 0..6 {
            let z = -36. + i as f32 * 13.;
            s.roundel(STONE, [x * 0.65, z], &[(0.68, 0.), (0.36, 13.)]);
            for j in 0..7 {
                let p = Vec2::new(x * 0.65, z);
                s.rod(
                    [57, 112, 61],
                    point(p, 13.),
                    point(p + radial(j, 7) * 4., 14.),
                    0.89,
                );
            }
        }
    }
    s.block(WHITE, [0., 0., 49., 121.], 0., 17.);
    s.taper(RED, [0., 0., 51., 122.], 17., 23., [3., 109.]);
    arcade(s, [0., 60.6, 40.], 1., 14., 3);
    s.block(WHITE, [-34., 49., 11., 11.], 0., 37.);
    clock(s, -34., 55., 31., 3.6);
    s.taper(RED, [-34., 49., 13., 13.], 37., 42., [4., 4.]);
}
pub(super) fn tokyo_station(s: &mut Site) {
    let postwar = s.phase == Some("postwar");
    let h = if postwar { 13. } else { 20. };
    s.block(BRICK, [0., 0., 330., 24.], 0., h);
    s.taper(TILE, [0., 0., 332., 26.], h, h + 5., [320., 2.]);
    for i in 0..if postwar { 2 } else { 3 } {
        let y = i as f32 * 6.;
        arcade(s, [0., 12., 324.], y + 1., 4.3, 60);
        s.block(PALE, [0., 12., 330., 1.], y + 5.5, y + 6.);
    }
    for x in [-118., 118.] {
        s.block(BRICK, [x, 0., 40., 39.], 0., h + 3.);
        s.block(PALE, [x, 0., 42., 41.], h + 3., h + 4.);
        arcade(s, [x, 19.5, 37.], 1., h, 5);
        if postwar {
            s.taper(TILE, [x, 0., 42., 42.], h + 4., h + 9., [29., 29.]);
        } else {
            s.dome_on(TILE, [x, 0.], h + 4., 20., 14.);
            s.roundel(COPPER, [x, 0.], &[(3., 37.), (2., 41.), (0., 44.)]);
            for dx in [-17., 17.] {
                s.roundel(TILE, [x + dx, 17.], &[(3., 24.), (0., 31.)]);
            }
        }
    }
    s.block(BRICK, [0., 9., 42., 31.], 0., h + 1.);
    arcade(s, [0., 24.5, 34.], 2., h - 2., 5);
    s.taper(TILE, [0., 9., 44., 32.], h + 1., h + 10., [30., 3.]);
}
pub(super) fn kuala_lumpur(s: &mut Site) {
    shed(s, [0., -10., 39., 178.], 8., 10., 4);
    s.block(WHITE, [-30., 0., 22., 187.], 0., 15.);
    for i in -14..=14 {
        let z = i as f32 * 6.;
        for y in [1., 8.] {
            s.block(DARK, [-41., z, 0.6, 4.], y, y + 4.);
            s.taper(DARK, [-41., z, 0.6, 4.], y + 4., y + 6., [0.6, 0.3]);
        }
    }
    for z in [-84., -49., 0., 49., 84.] {
        let h = if z == 0. { 26. } else { 20. };
        s.block(PALE, [-34., z, 20., 17.], 0., h);
        for x in [-41., -26.] {
            for i in 0..8 {
                let p = Vec2::new(x, z) + radial(i, 8) * 3.6;
                s.roundel(WHITE, p.into(), &[(0.43, h), (0.4, h + 5.)]);
            }
            s.turn(
                WHITE,
                [x, z],
                &[(4.6, h + 5.), (4.8, h + 7.), (3., h + 9.), (0.3, h + 12.)],
            );
        }
    }
}
