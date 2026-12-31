//! Fort Pampus: an island made of sand and piles in the mouth of the harbour, to keep ships from
//! Amsterdam. The city's real defence was to put the land under water, knee-deep: too deep to march
//! through and too shallow for a boat. Nobody ever tried. `+z` is south, where the boats land.
use super::*;

const CONCRETE: Colour = [168, 166, 156];
const GRASS: Colour = [118, 138, 80];
const STONES: Colour = [130, 128, 122];
const IRON: Colour = [84, 90, 88];
const GLASS: Colour = [104, 128, 134];
/// The rampart's crest, and the fort's half length and width.
const CREST: f32 = 7.4;
const FORT: Vec2 = Vec2::new(44., 28.);

fn oval(r: Vec2, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| radial(i, n) * r).collect()
}

pub(super) fn fort(s: &mut Site) {
    let n = s.steps(40, 24, 14);
    s.polygon(STONES, &oval(Vec2::new(98., 84.), n), 0., 1.);
    s.polygon(GRASS, &oval(Vec2::new(93., 79.), n), 0., 1.5);
    // The bank slopes up from the shore to the edge of the dry ditch.
    ramp(s, n);
    // The ditch's floor, and the fort: brick below, concrete above, grass on top.
    s.polygon(FLAGS, &oval(FORT + Vec2::splat(9.), n), 0., 1.7);
    s.polygon(BRICK, &oval(FORT, n), 0., 6.4);
    s.polygon(CONCRETE, &oval(FORT + Vec2::splat(0.5), n), 6.4, 8.6);
    let bare = s.phase == Some("bare");
    s.polygon(
        if bare { STONES } else { GRASS },
        &oval(FORT - Vec2::splat(5.), n),
        8.6,
        9.3,
    );
    windows(s);
    for x in [-19., 19.] {
        turret(s, Vec2::new(x, 0.), s.phase == Some("guns"));
    }
    s.block(CONCRETE, [0., 0., 11., 15.], 8.6, 11.2);
    // The bridge over the ditch, and the pier.
    s.block(CONCRETE, [0., FORT.y + 5., 4., 14.], 5.6, 6.3);
    s.block(FLAGS, [0., 62., 5., 34.], 0., 2.2);
    s.block(OAK, [-10., 92., 3., 26.], 0., 1.6);
    if s.phase == Some("visit") {
        s.with_finish(Finish::Glass, |s| {
            s.block(GLASS, [14., 58., 25., 11.], 1.4, 5.)
        });
        s.block(OAK, [14., 58., 27., 13.], 5., 5.5);
        for i in 0..5 {
            s.block([40, 52, 78], [-62. + 4. * i as f32, 14., 3., 11.], 1.4, 2.6);
        }
    }
    if !bare {
        for (i, x) in [-70., -60., 66., 74.].into_iter().enumerate() {
            tree(s, Vec2::new(x, if i % 2 == 0 { 34. } else { -20. }), 8., i);
        }
    }
}

fn ramp(s: &mut Site, n: usize) {
    let (out, top, inn) = (
        oval(Vec2::new(86., 72.), n),
        oval(FORT + Vec2::splat(14.), n),
        oval(FORT + Vec2::splat(9.), n),
    );
    for i in 0..n {
        let j = (i + 1) % n;
        let up = |v: Vec2, y: f32| point(v, y);
        let slope = [
            up(out[i], 1.4),
            up(out[j], 1.4),
            up(top[j], CREST),
            up(top[i], CREST),
        ];
        face(s.m.part(GRASS), &slope, Vec3::Y);
        let flat = [
            up(top[i], CREST),
            up(top[j], CREST),
            up(inn[j], CREST),
            up(inn[i], CREST),
        ];
        face(s.m.part(CONCRETE), &flat, Vec3::Y);
        let v = -(inn[i] + inn[j]).normalize_or_zero();
        let wall = [
            up(inn[i], 1.6),
            up(inn[j], 1.6),
            up(inn[j], CREST),
            up(inn[i], CREST),
        ];
        face(s.m.part(CONCRETE), &wall, point(v, 0.));
        // Boxes under the slope, so that the fly lands on it.
        let mid = 0.25 * (top[i] + top[j] + inn[i] + inn[j]);
        s.m.collide(point(mid, 0.5 * CREST), Vec3::new(9., CREST, 9.));
    }
}

fn windows(s: &mut Site) {
    let n = s.steps(28, 20, 10);
    for i in 0..n {
        let v = radial(i, n);
        let out = Vec2::new(v.x / FORT.x, v.y / FORT.y).normalize();
        let at = v * FORT * 0.996;
        s.light(DARK, point(at, 2.6), out, [2., 2.4], true);
    }
}

/// A round shield of cast steel with two guns that could reach the far shore.
fn turret(s: &mut Site, p: Vec2, guns: bool) {
    let n = s.steps(20, 14, 8);
    s.post(CONCRETE, p, &[(9., 8.6), (8.2, 10.)], n);
    if guns {
        s.post(
            IRON,
            p,
            &[(5.6, 9.8), (5.4, 11.), (3.8, 12.2), (0., 12.7)],
            n,
        );
        for z in [-1.1, 1.1] {
            let a = point(p + Vec2::new(0., -4.4) + Vec2::X * z, 11.2);
            s.beam(IRON, a, a + Vec3::new(0., 0.9, -5.4), 0.3);
        }
    } else {
        // The guns were melted down in the second war.
        s.post(DARK, p, &[(5.4, 9.9), (5.2, 10.06)], n);
    }
}
