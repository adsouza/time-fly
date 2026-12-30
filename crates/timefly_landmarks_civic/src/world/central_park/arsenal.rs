//! The Arsenal of 1851, older than the park: a brick store for the state's cannon, with eight-sided
//! turrets like a castle's. It has been a police station, the first home of the Museum of Natural
//! History, a weather station, and since 1934 the office of the city's parks.
//!
//! `+x` is uptown and `+z` toward Fifth Avenue, where its front and its steps are.
use super::*;

const BRICK: Colour = [148, 88, 70];
const STUCCO: Colour = [196, 174, 146];
const TRIM: Colour = [206, 196, 176];
const PANE: Colour = [58, 74, 82];
const STEPS: Colour = [164, 158, 148];

pub(super) fn arsenal(s: &mut Site) {
    let y = GRASS;
    // Its brick was under stucco until the parks department moved in.
    let (wall, finish) = if s.phase == Some("stucco") {
        (STUCCO, Finish::Matte)
    } else {
        (BRICK, Finish::Brick)
    };
    let main = [-0.4, 0., 58., 14.6];
    let middle = [-0.4, 0., 13., 16.6];
    for (rect, top) in [(main, 13.6), (middle, 16.6)] {
        s.with_finish(finish, |s| s.block(wall, rect, 0., y + top));
        let [x, z, l, w] = rect;
        s.block(TRIM, [x, z, l + 0.3, w + 0.3], y + top - 1.3, y + top - 0.9);
        s.block(TRIM, [x, z, l + 0.4, w + 0.4], 0., y + 1.1);
        let [hx, hz] = [0.5 * l - 0.3, 0.5 * w - 0.3];
        let ring =
            [[-hx, -hz], [hx, -hz], [hx, hz], [-hx, hz]].map(|[u, v]| Vec2::new(x + u, z + v));
        for i in 0..4 {
            s.merlons(
                wall,
                [ring[i], ring[(i + 1) % 4]],
                y + top,
                1.7,
                [0.95, 0.8, 0.5],
            );
        }
        let floors = [
            (y + 1.6, y + 4., Head::Flat),
            (y + 5.2, y + 7.6, Head::Flat),
            (y + 8.6, y + 11., Head::Round),
        ];
        s.windows([PANE, TRIM], rect, &floors, [3.2, 1.25]);
    }
    let turret = |s: &mut Site, at: [f32; 2], r: f32, top: f32| {
        let ring: Vec<Vec2> = (0..8)
            .map(|k| Vec2::from(at) + Vec2::from_angle(PI * (k as f32 + 0.5) / 4.) * r)
            .collect();
        s.with_finish(finish, |s| s.polygon(wall, &ring, 0., y + top));
        for (lo, hi, out) in [
            (0., 1.2, 0.15),
            (top - 1.6, top - 1.2, 0.2),
            (top, top + 0.35, 0.25),
        ] {
            let band: Vec<Vec2> = ring
                .iter()
                .map(|&p| p + (p - Vec2::from(at)).normalize() * out)
                .collect();
            s.polygon(TRIM, &band, y + lo, y + hi);
        }
        for i in 0..8 {
            s.merlons(
                wall,
                [ring[i], ring[(i + 1) % 8]],
                y + top + 0.35,
                1.3,
                [0.7, 0.75, 0.4],
            );
        }
        if s.near() {
            for i in 0..8 {
                let [a, b] = [ring[i], ring[(i + 1) % 8]];
                let mid = 0.5 * (a + b);
                let face = Wall::new(mid.into(), (mid - Vec2::from(at)).normalize().into(), s.lod);
                for lo in [2.4, 6., 9.6, 13.] {
                    if lo + 2.6 < top {
                        face.pane(
                            s.m.part(PANE),
                            Opening::new(0., 0.45, y + lo, y + lo + 1.7, Head::Flat),
                            0.03,
                        );
                    }
                }
            }
        }
    };
    for x in [-29.4, 28.6] {
        for z in [-7.4, 7.4] {
            turret(s, [x, z], 2.2, 16.6);
        }
    }
    for x in [-6.9, 6.1] {
        for z in [-8.3, 8.3] {
            turret(s, [x, z], 1.7, 19.);
        }
    }
    // The way in, up a flight of steps from Fifth Avenue.
    let front = Wall::new([-0.4, 8.32], [0., 1.], s.lod);
    let door = Opening::new(0., 2.2, y + 1.2, y + 4.6, Head::Round);
    front.pane(s.m.part([92, 60, 40]), door, 0.06);
    if s.near() {
        front.frame(s.m.part(TRIM), door, 0.5, 0.3);
    }
    for i in 0..6 {
        let far = 11.4 - 0.4 * i as f32;
        s.block(
            STEPS,
            [-0.4, 0.5 * (8. + far), 5., far - 8.],
            0.,
            y + 0.2 * (i + 1) as f32,
        );
    }
    s.beam(
        TRIM,
        Vec3::new(-0.4, y + 16., 0.),
        Vec3::new(-0.4, y + 25., 0.),
        0.08,
    );
    s.block([176, 48, 52], [0.8, 0., 2.2, 0.05], y + 23.4, y + 24.8);
}
