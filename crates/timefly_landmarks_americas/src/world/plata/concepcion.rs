//! Concepción de Chiquitos. The roof's held up by whole trees, with twists cut into them. A Swiss man showed
//! everybody how, and he made violins as well. `-x` is the front.
use super::*;

const PAINT: Colour = [236, 222, 188];
const OCHRE: Colour = [200, 132, 70];
const WOOD: Colour = [122, 76, 48];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let worn = phase == "worn";
    let wall = if worn { [196, 178, 146] } else { PAINT };
    let roof = if worn { [150, 96, 72] } else { TILES };
    s.block([190, 170, 142], [0., 0., 78., 32.], 0., 0.7);
    s.block(wall, [3., 0., 62., 20.], 0.6, 7.4);
    // One roof over all of it, that comes a long way out.
    s.ridged(roof, [0., 0., 78., 33.], 5.6, 9.6);
    let f = -28.04;
    // Under the gable the front's all painted.
    s.taper(wall, [f + 0.6, 0., 1., 20.], 7.4, 13.4, [1., 0.8]);
    let out = Vec2::NEG_X;
    for i in 0..9 {
        let x = -36. + 9. * i as f32;
        for side in [-1., 1.] {
            twisted(s, Vec2::new(x, 14.6 * side), 0.6, 6.2);
        }
    }
    for z in [-9., -3.4, 3.4, 9.] {
        twisted(
            s,
            Vec2::new(-36.6, z),
            0.6,
            if z.abs() > 5. { 8.6 } else { 11.6 },
        );
    }
    s.light(
        if worn { WOOD } else { OCHRE },
        Vec3::new(f, 0.7, 0.),
        out,
        [4., 5.4],
        false,
    );
    s.light(WOOD, Vec3::new(f - 0.06, 0.7, 0.), out, [2.8, 4.6], false);
    if !worn {
        s.medal(OCHRE, Vec3::new(f - 0.02, 9.4, 0.), out, 1.6);
        s.medal([250, 214, 96], Vec3::new(f - 0.08, 9.4, 0.), out, 1.1);
        for z in [-7., -4.4, 4.4, 7.] {
            pane(s, OCHRE, Vec3::new(f - 0.02, 0.8, z), out, [0.7, 6.2]);
        }
    }
    for side in [-1., 1.] {
        for i in 0..7 {
            let x = -22. + 8. * i as f32;
            sash(
                s,
                if worn { WOOD } else { OCHRE },
                Vec3::new(x, 2.8, 10.03 * side),
                Vec2::new(0., side),
                [1.3, 2.],
            );
        }
    }
    bells(s, Vec2::new(-44., 22.), roof);
    if phase == "new" {
        // It's band practice.
        for i in 0..6 {
            let p = Vec2::new(-45., -9. + 1.8 * i as f32);
            s.figure(LIME, p, 0., 1.6);
            s.block(WOOD, [p.x - 0.35, p.y + 0.2, 0.25, 0.7], 1., 1.3);
        }
        folk(s, &[(-48., 4.), (-49., 5.), (-50., -4.), (-47., 8.)], 0.);
    } else if worn {
        for i in 0..3 {
            s.beam(
                WOOD,
                Vec3::new(-10. + 14. * i as f32, 0.7, 19.6),
                Vec3::new(-10. + 14. * i as f32, 5.8, 16.),
                0.2,
            );
        }
        folk(s, &[(-46., 3.)], 0.);
    } else {
        folk(s, &[(-46., 3.), (-47., 4.), (-44., -6.), (-50., 8.)], 0.);
        for z in [-20., -28.] {
            palm(s, Vec2::new(-46., z), 0., 10.);
        }
    }
}

/// A tree trunk with a twist carved round it.
fn twisted(s: &mut Site, p: Vec2, y: f32, top: f32) {
    s.post(
        WOOD,
        p,
        &[
            (0.55, y),
            (0.55, y + 0.6),
            (0.38, y + 0.8),
            (0.38, top - 0.4),
            (0.6, top),
        ],
        8,
    );
    if s.near() {
        for i in 0..14 {
            let at = |k: f32| {
                point(
                    p + 0.4 * Vec2::from_angle(1.3 * k),
                    y + 0.9 + (top - y - 1.5) * k / 14.,
                )
            };
            s.rod(tone(WOOD, 30), at(i as f32), at(i as f32 + 1.), 0.1);
        }
    }
}

/// The bells live outside on four poles, with a roof and a ladder.
fn bells(s: &mut Site, p: Vec2, roof: Colour) {
    for v in [1., -1.] {
        for w in [1., -1.] {
            twisted(s, p + 2.2 * Vec2::new(v, w), 0., 14.);
        }
    }
    s.block(WOOD, [p.x, p.y, 5.6, 5.6], 8.4, 8.7);
    s.hipped(roof, [p.x, p.y, 7.6, 7.6], [13.8, 16.4]);
    for z in [-1., 1.] {
        s.post(
            [150, 116, 66],
            p + Vec2::new(0., z),
            &[(0.7, 10.6), (0.5, 11.4), (0.25, 12.1), (0., 12.2)],
            9,
        );
    }
    for i in 0..s.steps(14, 7, 0) {
        let t = i as f32 / 14.;
        s.beam(
            WOOD,
            Vec3::new(p.x - 6. + 3.6 * t, 8.4 * t, p.y - 0.5),
            Vec3::new(p.x - 6. + 3.6 * t, 8.4 * t, p.y + 0.5),
            0.07,
        );
    }
}
