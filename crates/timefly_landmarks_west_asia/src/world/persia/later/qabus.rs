//! Gonbad-e Qabus, 1006: a prince's tomb, ten sharp ribs of brick going 53 m straight up from a
//! mound on the plain. He is said to have hung over it in a coffin of glass.
use super::super::super::anatolia::on;
use super::*;

const MOUND: f32 = 9.;
const HILL: [(f32, f32); 4] = [(42., 0.), (37., 2.4), (25., 7.4), (19., MOUND)];
const BASE: f32 = 7.9;
const TIP: f32 = 9.5;

pub(super) fn tower(s: &mut Site) {
    let park = s.phase == Some("park");
    let slope = if park { GRASS } else { SCRUB };
    s.mound(slope, &HILL, 3.);
    s.with_finish(Finish::Brick, |s| {
        s.post(
            FIRED,
            Vec2::ZERO,
            &[(10.2, MOUND - 0.4), (10., MOUND + 0.9)],
            20,
        );
        let eaves = MOUND + 37.;
        star(s, FIRED, [MOUND, eaves], 1.);
        // Two bands of writing between the ribs, the only words on it.
        if s.full() {
            for i in 0..10 {
                let out = radial(2 * i + 1, 20);
                let along = out.perp() * 1.1;
                for y in [MOUND + 8., eaves - 3.2] {
                    let at = |k: f32, y: f32| point(out * (BASE + 0.12) + along * k, y);
                    let words = [at(-1., y), at(1., y), at(1., y + 0.9), at(-1., y + 0.9)];
                    face(s.m.part(CREAM), &words, point(out, 0.));
                }
            }
        }
        let n = s.steps(24, 14, 8);
        let cone = [(TIP + 0.2, eaves), (TIP, eaves + 0.6), (0., eaves + 16.2)];
        s.post(BUFF, Vec2::ZERO, &cone, n);
        s.block(BUFF, [0., 8.6, 2.6, 1.8], MOUND, MOUND + 7.);
        s.panel(NIGHT, Vec2::new(0., 9.5), Vec2::Y, [1.6, 5.6], MOUND);
        // One small window high up, to the east.
        s.block(NIGHT, [6.2, 0., 1.2, 0.8], eaves + 4.6, eaves + 6.);
    });
    if park {
        for k in 0..s.steps(24, 12, 6) {
            let n = s.steps(24, 12, 6) as f32;
            let z = 40. - 28. * k as f32 / n;
            let y = on(&HILL, z - 14. / n) + 0.2;
            s.block(FLAGS, [0., z, 5., 28. / n + 0.1], 0., y.max(LOW));
        }
        for i in 0..12 {
            let p = radial(2 * i + 1, 24) * 37.;
            if p.x.abs() > 5. {
                s.cypress(p, 1., 8. + 3. * spread(i));
            }
        }
    }
}

/// The ribbed shaft: a star of ten right angles.
fn star(s: &mut Site, c: Colour, [lo, hi]: [f32; 2], scale: f32) {
    let line: Vec<_> = (0..20)
        .map(|i| radial(i, 20) * scale * if i % 2 == 0 { TIP } else { BASE })
        .collect();
    let line = if s.near() {
        line
    } else {
        line.into_iter().step_by(2).collect()
    };
    prism(s.m.part(c), &line, lo, hi, true);
    for turn in 0..3 {
        s.m.colliders
            .push(super::super::super::super::models::Collider {
                shell: None,
                yaw: turn as f32 * PI / 6.,
                centre: Vec3::Y * 0.5 * (lo + hi),
                half: Vec3::new(8.1, 0.5 * (hi - lo), 5.4),
            });
    }
}
