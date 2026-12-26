//! Istanbul Golden Horn & Bosphorus crossings: Galata Bridge (1845/1912/1994),
//! 15 July Martyrs Bridge (1973), Fatih Sultan Mehmet Bridge (1988), and
//! Yavuz Sultan Selim hybrid cable-stayed/suspension bridge (2016).
use super::*;

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "galata" => galata(s),
        "bosphorus" => bosphorus(s),
        "fsm" => fsm(s),
        "yss" => yss(s),
        _ => return None,
    }
    Some(())
}

pub(super) fn galata(s: &mut Site) {
    match s.phase.unwrap_or("bascule") {
        "timber" => {
            // 1845 Valide Sultan wooden pontoon bridge across the Golden Horn.
            s.block(OAK, [0., 0., 490., 18.], 3.2, 5.2);
            let n = s.steps(16, 10, 6);
            for i in 0..=n {
                let x = -230. + 460. * i as f32 / n as f32;
                s.block(DARK, [x, 0., 8., 22.], -1., 3.2);
            }
        }
        "pontoon" => {
            // 1912 fourth steel pontoon bridge with lower promenade deck.
            s.block(IRON, [0., 0., 480., 25.], 4.5, 7.2);
            s.block(STONE, [0., 0., 480., 22.], 1.2, 2.2);
            let n = s.steps(18, 12, 6);
            for i in 0..=n {
                let x = -225. + 450. * i as f32 / n as f32;
                s.block(DARK, [x, 0., 11., 28.], -1., 4.5);
            }
        }
        _ => {
            // 1994 fifth double-deck bascule bridge (490 m × 42 m).
            s.block(WHITE, [0., 0., 490., 42.], 7.0, 9.8);
            s.block(IRON, [0., 0., 490., 38.], 2.5, 4.0);
            for side in SIDES {
                for x in [-190., -115., -45., 45., 115., 190.] {
                    s.block(STONE, [x, side * 16., 7.0, 6.0], -4., 7.0);
                }
            }
        }
    }
}

pub(super) fn bosphorus(s: &mut Site) {
    // 15 July Martyrs Bridge (1973): 1,074 m main span, 64 m deck, 165 m towers, 33.4 m wide.
    suspension::Suspension {
        half_span: 537.,
        anchor: 780.,
        width: 33.4,
        deck: 64.,
        crown: 162.4,
        sag: 92.,
        cable: 0.9,
        paint: [194, 200, 204],
    }
    .steel(s, 0., 4.5, false);
}

pub(super) fn fsm(s: &mut Site) {
    // Fatih Sultan Mehmet Bridge (1988): 1,090 m main span, 64 m deck, 165 m towers, 39.4 m wide.
    suspension::Suspension {
        half_span: 545.,
        anchor: 755.,
        width: 39.4,
        deck: 64.,
        crown: 162.4,
        sag: 94.,
        cable: 0.95,
        paint: [176, 186, 192],
    }
    .steel(s, 30., 4.5, false);
}

pub(super) fn yss(s: &mut Site) {
    // Yavuz Sultan Selim Bridge (2016): hybrid cable-stayed/suspension bridge,
    // 1,408 m main span, 322 m white concrete A-frame towers, 58.5 m wide deck at 70 m clearance.
    let half_span = 704.0_f32;
    let anchor = 1080.0_f32;
    let width = 58.5_f32;
    let deck = 70.0_f32;
    let crown = 322.0_f32;
    // Main road & central rail deck.
    s.block(IRON, [0., 0., anchor * 2., width], deck - 4.0, deck);
    s.block(DARK, [0., 0., anchor * 2., 14.0], deck, deck + 0.8);
    // Twin 322 m A-frame white concrete pylons & cross-beams.
    for side in SIDES {
        let x = side * half_span;
        s.taper(
            STONE,
            [x, 0., 36., width + 32.],
            -8.,
            16.,
            [30., width + 24.],
        );
        for z_sign in SIDES {
            let z_base = z_sign * (width * 0.5 + 10.0);
            let z_top = z_sign * 4.5;
            s.beam(
                WHITE,
                Vec3::new(x, 12., z_base),
                Vec3::new(x, crown - 6.5, z_top),
                6.5,
            );
        }
        // Horizontal portal cross-beams.
        for h in [deck - 6.0, 210.0, crown - 18.0] {
            let t = (h - 12.0) / (crown - 18.5);
            let zw = (width * 0.5 + 10.0) * (1.0 - t) + 4.5 * t;
            s.beam(WHITE, Vec3::new(x, h, -zw), Vec3::new(x, h, zw), 3.5);
        }
        // Gravity anchorages.
        s.taper(
            STONE,
            [side * (anchor - 18.), 0., 42., width + 14.],
            -8.,
            deck + 3.,
            [28., width + 6.],
        );
    }
    // Parabolic main suspension cables.
    let segs = s.steps(32, 20, 12);
    for z_sign in SIDES {
        let z = z_sign * (width * 0.5 - 2.0);
        for side in SIDES {
            let at = |t: f32| {
                if t <= 1.0 {
                    Vec3::new(side * half_span * t, crown - 220.0 * (1.0 - t * t), z)
                } else {
                    let u = t - 1.0;
                    Vec3::new(
                        side * (half_span + u * (anchor - half_span)),
                        deck + (crown - deck) * (1.0 - u),
                        z,
                    )
                }
            };
            for i in 0..2 * segs {
                let a = at(i as f32 / segs as f32);
                let b = at((i + 1) as f32 / segs as f32);
                s.rod(METAL, a, b, 0.85);
            }
        }
    }
    // Fan stay cables on both sides of each pylon.
    let stays = s.steps(14, 9, 5);
    for side in SIDES {
        let px = side * half_span;
        for z_sign in SIDES {
            let z = z_sign * (width * 0.5 - 1.5);
            for i in 1..=stays {
                let t = i as f32 / stays as f32;
                let ay = crown - 18.0 - t * 90.0;
                let reach = 40.0 + t * 440.0;
                s.rod(
                    METAL,
                    Vec3::new(px, ay, z_sign * 4.5),
                    Vec3::new(px - side * reach, deck, z),
                    0.35,
                );
                if reach < anchor - half_span - 20.0 {
                    s.rod(
                        METAL,
                        Vec3::new(px, ay, z_sign * 4.5),
                        Vec3::new(px + side * reach, deck, z),
                        0.35,
                    );
                }
            }
        }
    }
}
