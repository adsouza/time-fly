//! The emperor's stud farm at Kladruby: white horses for weddings and coronations, black ones for bishops.
//! The castle and church are of the 1770s, after the fire of 1757, and the big stables of 1844. `+x` is
//! east-south-east.
use super::*;

const YELLOW: Colour = [230, 204, 138];
const TRIM: Colour = [244, 238, 220];
const YARD: Colour = [204, 184, 144];
const GREY: Colour = [232, 230, 224];
const BLACK: Colour = [46, 42, 42];

pub(super) fn stud(s: &mut Site) {
    let new = s.phase == Some("now");
    s.block(GRASS, [0., 0., 172., 92.], 0., LOW);
    s.block(YARD, [0., 4., 158., 46.], 0., LOW + 0.05);
    s.with_finish(Finish::Plaster, |s| {
        range(s, [-31.5, -30., 33., 18.], 8.6, 6.);
        range(s, [0., -30., 30., 13.], 7.4, 5.);
        range(s, [30.5, -30., 33., 18.], 8.6, 6.);
        chapel(s);
        range(s, [0., 33., if new { 158. } else { 90. }, 12.], 5.6, 5.);
        if new {
            for x in [-50., 50.] {
                // Each stable shuts in a small yard of its own.
                for at in [
                    [x, -4.5, 58., 11.],
                    [x - 23.5, 14., 11., 26.],
                    [x + 23.5, 14., 11., 26.],
                ] {
                    range(s, at, 5.6, 5.);
                }
            }
            for x in [-50., 0., 50.] {
                portal(s, Vec2::new(x, if x == 0. { 26.9 } else { -10.1 }));
            }
        }
    });
    paddock(s);
    for i in 0..8 {
        let x = -77. + 22. * i as f32;
        if i != 3 && i != 4 {
            tree(s, Vec2::new(x, -41.), 11. + (i % 3) as f32, i % 2);
        }
    }
}

/// A long yellow house with white corners, a red hipped roof and windows all round.
fn range(s: &mut Site, at: [f32; 4], top: f32, rise: f32) {
    let [x, z, l, w] = at;
    s.block(YELLOW, at, 0., top);
    s.block(TRIM, [x, z, l + 0.5, w + 0.5], top - 0.5, top);
    s.block(TRIM, [x, z, l + 0.3, w + 0.3], 0., 1.2);
    s.ridged(TILES, [x, z, l + 1., w + 1.], top, rise);
    if top > 7. {
        windows_round(s, at, &[[1.8, 1.9], [5.2, 1.9]], [3.6, 1.2]);
        return;
    }
    // Stable windows are half circles, high up, so that nobody looks out and gets ideas.
    if !s.near() {
        return;
    }
    let o = Vec2::new(x, z);
    for v in SIDES {
        let [far, long] = if v.x == 0. { [w, l] } else { [l, w] };
        for u in bays(long - 2., (long / 5.).round().max(1.) as usize) {
            let p = o + v * (0.5 * far + 0.05) + v.perp() * u;
            s.light(TRIM, point(p, 2.7), v, [2.5, 1.6], false);
            s.light(PANE, point(p + v * 0.05, 2.85), v, [2., 1.25], false);
        }
    }
}

/// A gate with a flat gable over it.
fn portal(s: &mut Site, p: Vec2) {
    let v = Vec2::NEG_Y;
    s.block(YELLOW, [p.x, p.y + 0.6, 8., 1.4], 0., 7.);
    let line = [[4.3, 0.], [0., 2.4], [-4.3, 0.]].map(Vec2::from);
    standing(s, TRIM, point(p, 7.), v, &line, 1.2);
    let at = point(p + v * 0.16, LOW);
    s.light(TRIM, at, v, [4.4, 5.4], false);
    s.light(OAK, at + point(v * 0.06, 0.), v, [3.4, 4.7], false);
}

/// The church of St Wenceslas and St Leopold is part of the row, with a small clock tower.
fn chapel(s: &mut Site) {
    let p = Vec2::new(0., -33.);
    s.block(YELLOW, [p.x, p.y, 6., 8.], 0., 14.);
    s.block(TRIM, [p.x, p.y, 6.6, 8.6], 13.4, 14.);
    let v = Vec2::NEG_Y;
    s.light(TRIM, point(p + v * 4.05, LOW), v, [3., 4.4], false);
    s.light(OAK, point(p + v * 4.12, LOW), v, [2.2, 3.8], false);
    s.medal(TRIM, point(p + v * 4.05, 11.), v, 1.3);
    s.medal(DARK, point(p + v * 4.1, 11.), v, 1.);
    s.light(PANE, point(p + v * 4.05, 6.2), v, [1.5, 2.8], false);
    s.taper(COPPER, [p.x, p.y, 7., 9.], 14., 16., [3., 3.]);
    s.post(TRIM, p, &[(1.3, 15.8), (1.3, 18.2)], 8);
    s.post(
        COPPER,
        p,
        &[(1.7, 18.2), (1.5, 19.4), (0.4, 20.6), (0.1, 22.4)],
        8,
    );
    cross(s, p, 22.2, 1.6);
}

/// A ring of rails with horses in it, all white but one.
fn paddock(s: &mut Site) {
    let n = 14;
    let ring: Vec<_> = (0..=n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            Vec2::new(17. * a.cos(), 6. + 11. * a.sin())
        })
        .collect();
    s.polygon(GRASS, &ring[..n], LOW - 0.1, LOW + 0.1);
    fence(s, &ring);
    for (x, z, yaw, c) in [
        (-9., 3., 0.4, GREY),
        (-3., 9., 2.6, GREY),
        (4., 2., -0.6, GREY),
        (9., 8., 3.4, GREY),
        (1., 12.5, 1.2, BLACK),
        (-11., 9., 5., GREY),
    ] {
        s.placed(Vec2::new(x, z), yaw, |s| horse(s, c));
    }
}

fn horse(s: &mut Site, c: Colour) {
    let y = LOW + 0.1;
    s.beam(
        c,
        Vec3::new(-0.8, y + 1.3, 0.),
        Vec3::new(0.7, y + 1.35, 0.),
        0.62,
    );
    s.beam(
        c,
        Vec3::new(0.6, y + 1.4, 0.),
        Vec3::new(1.15, y + 2.1, 0.),
        0.34,
    );
    // Kladrubers are known for their big noses.
    s.beam(
        c,
        Vec3::new(1.05, y + 2.15, 0.),
        Vec3::new(1.75, y + 1.8, 0.),
        0.26,
    );
    s.beam(
        c,
        Vec3::new(-0.9, y + 1.45, 0.),
        Vec3::new(-1.15, y + 0.6, 0.),
        0.14,
    );
    for x in [-0.7, 0.6] {
        for z in [-0.2, 0.2] {
            s.beam(c, Vec3::new(x, y, z), Vec3::new(x, y + 1.2, z), 0.16);
        }
    }
}
