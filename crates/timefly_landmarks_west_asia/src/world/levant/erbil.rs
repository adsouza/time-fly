//! Erbil's citadel: a town on a hill made of all the towns before it. `x` runs east, `z` south.
use super::*;

const TAN: Colour = [204, 172, 122];
const BRICKWORK: Colour = [186, 150, 104];
/// The hill's height today.
const H: f32 = 28.;
/// The mapped line of the outer houses.
const RIM: [[f32; 2]; 22] = [
    [158., 90.],
    [191., 46.],
    [203., 13.],
    [214., 5.],
    [202., -5.],
    [230., -75.],
    [222., -104.],
    [165., -171.],
    [97., -223.],
    [46., -228.],
    [18., -220.],
    [-80., -156.],
    [-186., -58.],
    [-201., -17.],
    [-181., 22.],
    [-158., 56.],
    [-75., 126.],
    [-8., 138.],
    [47., 122.],
    [59., 131.],
    [127., 111.],
    [146., 100.],
];
/// Where the southern and northern gates stand.
const SOUTH: Vec2 = Vec2::new(70., 124.);
const NORTH: Vec2 = Vec2::new(-6., -199.);

pub(super) fn citadel(s: &mut Site) {
    let rim = RIM.map(Vec2::from);
    let h = match s.phase {
        Some("town") => 14.,
        Some("temple") => 21.,
        _ => H,
    };
    // The sides rise at about 45 degrees.
    let foot = rim.map(|p| p + p.normalize() * h);
    s.hill(EARTH, EARTH, &foot, &rim, h);
    let within = |p: Vec2, share: f32| p.length() < share * reach(&rim, p.normalize_or(Vec2::X));
    match s.phase {
        Some("town") => {
            s.houses([10., -40., 430., 350.], h, 21., 3.8, |p| within(p, 0.93));
            return;
        }
        Some("temple") => {
            ishtar(s, h);
            wall(s, &rim, h);
            s.houses([10., -40., 430., 350.], h, 23., 4., |p| {
                within(p, 0.88) && (p - Vec2::new(20., -50.)).abs().max_element() > 48.
            });
            return;
        }
        Some("fort") => wall(s, &rim, h),
        _ => houses_round(s, &rim),
    }
    let now = s.phase == Some("now");
    s.houses([10., -40., 430., 350.], H, 23., 5.4, |p| {
        // Sixty houses were pulled down for a road from gate to gate.
        let t = (p.y - NORTH.y) / (SOUTH.y - NORTH.y);
        let road = NORTH.lerp(SOUTH, t.clamp(0., 1.));
        let clear = if now { 24. } else { 9. };
        let gone = now && spread((p.x * 3. + p.y * 7.).abs() as usize) < 0.35;
        within(p, 0.84) && (p.x - road.x).abs() > clear && !gone
    });
    if now {
        s.block(PLASTER, [32., -30., 8., 8.], H, H + 0.3);
        segment(&mut s.m, PLASTER, NORTH, SOUTH, H - 1., H + 0.2, 9.);
        s.post(
            TIMBER,
            Vec2::new(32., -30.),
            &[(0.18, H), (0.1, H + 30.)],
            6,
        );
        s.block([190, 58, 48], [35., -30., 5.6, 0.1], H + 27.4, H + 28.7);
        s.block(PLASTER, [35., -30., 5.6, 0.1], H + 26.1, H + 27.4);
        s.block(LEAF, [35., -30., 5.6, 0.1], H + 24.8, H + 26.1);
        s.block([238, 196, 60], [35., -30., 1.3, 0.14], H + 26.1, H + 27.4);
    }
    if s.phase != Some("fort") {
        // The one large mosque, with its bath.
        let p = Vec2::new(62., -52.);
        s.block(BRICKWORK, [p.x, p.y, 28., 24.], H, H + 6.4);
        s.dome_on(PLASTER, [p.x + 4., p.y], H + 6.4, 5.4, 4.6);
        s.post(
            BRICKWORK,
            p + Vec2::new(-11., 9.),
            &[(1.5, H), (1.2, H + 21.)],
            12,
        );
        s.dome_on(BRICKWORK, [p.x - 11., p.y + 9.], H + 21., 1.5, 1.8);
    }
    gate(s);
}

/// The house of Ishtar of Arbela, bright with glaze.
fn ishtar(s: &mut Site, h: f32) {
    let p = Vec2::new(20., -50.);
    let none = [0., 0.];
    s.with_finish(Finish::Plaster, |s| {
        s.room(
            PLASTER,
            [p.x, p.y, 78., 70.],
            6.,
            [h, h + 11.],
            [none, none, none, [6., 8.]],
        );
        s.teeth(PLASTER, [p.x, p.y, 78., 70.], h + 11., 3.2);
        s.block(PLASTER, [p.x, p.y - 18., 50., 22.], h, h + 15.);
        s.block(
            [58, 96, 148],
            [p.x, p.y - 18., 50.3, 22.3],
            h + 12.,
            h + 13.4,
        );
        s.teeth(PLASTER, [p.x, p.y - 18., 50., 22.], h + 15., 3.);
        s.block(DARK, [p.x, p.y - 6.95, 4., 0.06], h, h + 6.);
        for side in [-1., 1.] {
            let at = [p.x + side * 8., p.y + 35., 9., 9.];
            s.block(PLASTER, at, h, h + 16.);
            s.teeth(PLASTER, at, h + 16., 2.4);
        }
    });
}

fn wall(s: &mut Site, rim: &[Vec2], h: f32) {
    for (i, &a) in rim.iter().enumerate() {
        let b = rim[(i + 1) % rim.len()];
        segment(&mut s.m, MUD, a, b, h - 2., h + 9., 4.);
        let n = ((b - a).length() / 30.) as usize + 1;
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            s.placed(p, (b - a).to_angle(), |s| {
                s.block(MUD, [0., 0., 8., 8.], h - 3., h + 12.);
                s.teeth(MUD, [0., 0., 8., 8.], h + 12., 2.6);
            });
        }
    }
}

/// About a hundred tall houses, shoulder to shoulder, make the outer wall.
fn houses_round(s: &mut Site, rim: &[Vec2]) {
    let mut seed = 0;
    for (i, &a) in rim.iter().enumerate() {
        let b = rim[(i + 1) % rim.len()];
        let long = (b - a).length();
        let n = (long / 12.5).round().max(1.) as usize;
        for k in 0..n {
            seed += 1;
            let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
            if p.distance(SOUTH) < 15. || p.distance(NORTH) < 9. {
                continue;
            }
            let wide = long / n as f32;
            let h = 7. + 4.6 * spread(seed);
            let deep = 12. + 4. * spread(seed + 50);
            let c = [TAN, BRICKWORK, TAN, PLASTER][seed % 4];
            // Outward is `-z` once turned to run along the rim.
            let mut yaw = (b - a).to_angle();
            if Vec2::from_angle(yaw).perp().dot(p) > 0. {
                yaw += PI;
            }
            s.placed(p, yaw, |s| {
                let z = 0.5 * deep - 1.5 * spread(seed + 9);
                let front = z - 0.5 * deep;
                s.block(c, [0., z, wide + 0.4, deep], H - 5., H + h);
                if !s.near() {
                    return;
                }
                s.block(BRICKWORK, [0., front, wide, 0.5], H + h - 0.7, H + h);
                // Sloping buttresses hold the oldest fronts up.
                if seed % 3 == 0 {
                    for u in [-0.36, 0.36] {
                        let at = [u * wide, front - 0.8, 1.6, 1.8];
                        s.taper(BRICKWORK, at, H - 8., H + 0.6 * h, [1.4, 0.3]);
                    }
                }
                let bays = if seed % 2 == 0 { 3 } else { 4 };
                for j in 0..bays {
                    let u = wide * ((j as f32 + 0.5) / bays as f32 - 0.5);
                    let at = Vec3::new(u, H + 0.5 * h, front - 0.02);
                    let line = arch(1.5, 2.6, seed % 5 == 0, s.steps(3, 1, 1));
                    s.relief(DARK, at, Vec2::NEG_Y, &line, 0.06);
                    if s.full() && seed % 4 == 1 {
                        s.block(TIMBER, [u, front - 0.5, 1.9, 1.], at.y - 0.4, at.y - 0.2);
                    }
                }
            });
        }
    }
}

/// The southern gate and the ramp to it.
fn gate(s: &mut Site) {
    let out = Vec2::new(0.12, 1.).normalize();
    let deep = if s.phase == Some("fort") { 12. } else { 15. };
    s.placed(SOUTH - out * 2., out.to_angle() - PI * 0.5, |s| {
        let none = [0., 0.];
        let h = H + 11.;
        s.room(
            BRICKWORK,
            [0., 0., 26., deep],
            2.,
            [H - 6., h],
            [none, none, [5., 13.], [5., 13.]],
        );
        s.block(EARTH, [0., 0., 5., deep], H - 6., H + 0.1);
        s.block(ROOF, [0., 0., 26., deep], h, h + 0.4);
        s.teeth(BRICKWORK, [0., 0., 26., deep], h + 0.4, 2.8);
        if s.near() {
            let line = arch(7.4, 9.4, true, s.steps(6, 3, 2));
            let at = Vec3::new(0., H + 0.2, 0.5 * deep + 0.02);
            s.relief(TAN, at, Vec2::Y, &line, 0.3);
            let line = arch(5., 7., true, s.steps(6, 3, 2));
            s.relief(DARK, at + Vec3::Z * 0.32, Vec2::Y, &line, 0.04);
            for side in [-1., 1.] {
                for y in [1., 6.] {
                    let line = arch(2.4, 3.6, true, s.steps(4, 2, 1));
                    let at = Vec3::new(side * 8.6, H + y, 0.5 * deep + 0.02);
                    s.relief(DARK, at, Vec2::Y, &line, 0.05);
                }
            }
        }
        s.climb(
            EARTH,
            Vec3::new(0., 0., 0.5 * deep + 27.),
            Vec3::new(0., H, 0.5 * deep),
            9.,
            0.,
        );
    });
}
