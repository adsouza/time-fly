//! Antigua Guatemala: the arch the nuns crossed the street by, the church of La Merced and the
//! cathedral that an earthquake broke.
use super::anatolia::arch;
use super::*;

const OCHRE: Colour = [226, 172, 74];
const TILE: Colour = [168, 92, 62];
const BROKEN: Colour = [176, 158, 132];
const DOORS: Colour = [92, 62, 42];

/// The bridge of Santa Catalina. The street runs under it along `z`.
pub(super) fn arch_over_street(s: &mut Site) {
    let clock = s.phase == Some("clock");
    let wall = if clock { OCHRE } else { LIMEWASH };
    s.with_finish(Finish::Plaster, |s| {
        // One wide arch, with the hidden passage over it.
        s.bay(wall, Vec2::ZERO, 0., [6.6, 5.4, 6.6], [3.7, 5.], false);
        s.block(LIMEWASH, [0., 0., 10.6, 5.4], 6.6, 7.);
        s.block(wall, [0., 0., 10.3, 5.], 7., 10.);
        s.block(LIMEWASH, [0., 0., 10.8, 5.6], 10., 10.4);
        s.gable(TILE, [0., 0., 10.8, 5.4], 10.4, 1.3);
        for side in [-1., 1.] {
            for x in [-3.3, 0., 3.3] {
                s.block(LIMEWASH, [x, side * 2.52, 1.5, 0.16], 7.5, 9.4);
                s.block(DARK, [x, side * 2.58, 0.9, 0.14], 7.8, 9.1);
            }
            for x in [-4.6, 4.6] {
                s.block(LIMEWASH, [x, side * 2.55, 0.6, 0.2], 0., 6.6);
            }
        }
        if !clock {
            return;
        }
        // The clock's little tower, with a dome.
        s.block(OCHRE, [0., 0., 3.4, 3.2], 10.4, 14.2);
        s.block(LIMEWASH, [0., 0., 3.8, 3.6], 14.2, 14.6);
        for side in [-1., 1.] {
            let disc: Vec<_> = (0..16).map(|i| radial(i, 16) * 0.95).collect();
            let at = Vec3::new(0., 12.6, side * 1.6);
            s.relief(LIMEWASH, at, Vec2::Y * side, &disc, 0.12);
            for (l, h) in [(0.12, 0.72), (0.5, 0.12)] {
                s.block(DARK, [0., side * 1.76, l, 0.08], 12.6, 12.6 + h);
            }
        }
        for side in [-1., 1.] {
            for u in [-1.2, 1.2] {
                s.block(LIMEWASH, [u, side * 1.2, 0.5, 0.5], 14.6, 16.4);
            }
        }
        s.block(LIMEWASH, [0., 0., 3.1, 3.1], 16.4, 16.7);
        s.dome_on(OCHRE, [0., 0.], 16.7, 1.4, 1.3);
        s.block(DARK, [0., 0., 0.12, 0.12], 18., 19.);
        s.block(DARK, [0., 0., 0.7, 0.12], 18.5, 18.64);
    });
}

/// The church of La Merced: low and thick against earthquakes, and all over white stucco vines.
/// Its front looks west, along `-x`.
pub(super) fn merced(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        let (front, back) = (-31., 33.);
        // Nave and aisles, with a door in the front.
        s.room(
            OCHRE,
            [1., 0., back - front - 4., 24.],
            2.2,
            [0., 9.],
            [[3.4, 6.], [0.; 2], [0.; 2], [0.; 2]],
        );
        for side in [-1., 1.] {
            s.block(LIMEWASH, [1., side * 8.6, 60., 7.4], 9., 9.8);
            s.block(OCHRE, [1., side * 5.6, 60., 1.6], 9.8, 12.4);
            for i in 0..5 {
                let x = -21. + 11. * i as f32;
                s.dome_on(LIMEWASH, [x, side * 8.6], 9.8, 2.6, 1.7);
                s.block(LIMEWASH, [x + 5.5, side * 5.4, 1.8, 1.8], 0., 9.);
                s.taper(OCHRE, [x + 5.5, side * 12.8, 1.8, 2.2], 0., 8.4, [1.8, 0.6]);
                s.block(DARK, [x, side * 12.06, 1.3, 0.2], 5.2, 7.4);
            }
        }
        s.block(LIMEWASH, [1., 0., 60., 11.6], 12.4, 13.2);
        for i in 0..4 {
            s.dome_on(LIMEWASH, [-19. + 10. * i as f32, 0.], 13.2, 4.2, 2.2);
        }
        // The great dome over the crossing, with its lantern.
        s.turn(OCHRE, [21., 0.], &[(5.8, 13.2), (5.8, 16.2)]);
        s.dome_on(LIMEWASH, [21., 0.], 16.2, 5.8, 5.2);
        s.turn(OCHRE, [21., 0.], &[(1.1, 21.2), (1.1, 23.2), (0., 24.2)]);
        west_front(s, front);
    });
}

/// A front like an altar: two stories of white columns between two squat towers.
fn west_front(s: &mut Site, x: f32) {
    // The wall over the door, then the wall on each side of it.
    s.block(OCHRE, [x, 0., 3.6, 3.4], 6., 13.4);
    for side in [-1., 1.] {
        s.block(OCHRE, [x, side * 5.1, 3.6, 6.8], 0., 13.4);
    }
    let face = x - 1.8;
    for (y0, y1) in [(0.9, 6.6), (7.4, 12.4)] {
        for side in [-1., 1.] {
            for z in [2.4, 4.3, 7.8] {
                let p = [face - 0.36, side * z];
                s.block(LIMEWASH, [p[0], p[1], 0.8, 0.95], y0 - 0.9, y0);
                s.roundel(
                    LIMEWASH,
                    p,
                    &[(0.36, y0), (0.4, 0.5 * (y0 + y1)), (0.3, y1)],
                );
                s.block(LIMEWASH, [p[0], p[1], 0.8, 0.95], y1, y1 + 0.4);
                if s.full() {
                    // Stucco vines and lions between the columns.
                    for k in 0..4 {
                        let y = y0 + (y1 - y0) * (k as f32 + 0.5) / 4.;
                        s.block(
                            LIMEWASH,
                            [face - 0.08, side * (z - 0.95), 0.16, 0.5],
                            y - 0.35,
                            y + 0.35,
                        );
                    }
                }
            }
            // A saint in his niche.
            let z = side * 6.1;
            s.block(DARK, [face - 0.06, z, 0.16, 1.2], y0 + 1., y1 - 1.);
            s.figure(LIMEWASH, Vec2::new(face - 0.3, z), y0 + 1.1, 1.8);
        }
        s.block(LIMEWASH, [face - 0.3, 0., 1., 17.4], y1 + 0.4, y1 + 0.8);
    }
    s.block(DARK, [face - 0.06, 0., 0.16, 2.2], 8.4, 11.4);
    // The curled gable.
    for (w, lo, hi) in [(12., 13.4, 14.6), (7.6, 14.6, 16.), (3.6, 16., 17.4)] {
        s.block(OCHRE, [x, 0., 2., w], lo, hi);
        s.block(LIMEWASH, [x, 0., 2.4, w + 0.4], hi - 0.3, hi);
    }
    s.block(LIMEWASH, [x, 0., 0.3, 0.3], 17.4, 19.);
    s.block(LIMEWASH, [x, 0., 0.3, 1.1], 18.2, 18.5);
    for side in [-1., 1.] {
        let z = side * 12.4;
        s.block(OCHRE, [x + 1., z, 8., 8.], 0., 10.4);
        s.block(LIMEWASH, [x + 1., z, 8.5, 8.5], 10.4, 10.9);
        // The bells hang in arches on every side.
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                s.block(OCHRE, [x + 1. + a * 2.4, z + b * 2.4, 2., 2.], 10.9, 14.4);
            }
        }
        s.block(DOORS, [x + 1., z, 1., 1.], 12.4, 13.6);
        s.block(LIMEWASH, [x + 1., z, 7.2, 7.2], 14.4, 14.9);
        s.dome_on(LIMEWASH, [x + 1., z], 14.9, 3.2, 1.8);
    }
}

/// The cathedral of Santiago: whole, then broken in 1773, then with a small church in its front.
/// Its front looks west over the plaza.
pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase;
    let whole = phase == Some("whole");
    let parish = phase == Some("parish");
    let c = if whole { LIMEWASH } else { BROKEN };
    let (west, east) = (-44., 45.);
    s.with_finish(Finish::Plaster, |s| {
        // Five aisles: piers in rows, eight bays long, carrying arches.
        let bays = 8;
        let first = if parish { 2 } else { 0 };
        let step = 10.6;
        for i in first..bays {
            for (j, z) in [-20.4, -7.4, 7.4, 20.4].into_iter().enumerate() {
                let x = west + 7. + step * i as f32;
                let stands = whole || spread(i * 7 + j * 3) > 0.16;
                let h = if j == 1 || j == 2 { 12. } else { 9. };
                let h = if stands { h } else { 3.6 };
                s.block(c, [x, z, 2.3, 2.3], 0., h);
                if stands {
                    s.block(c, [x, z, 2.8, 2.8], h - 0.7, h);
                }
                let next = whole || stands && spread((i + 1) * 7 + j * 3) > 0.16;
                if i + 1 < bays && next {
                    let mid = Vec2::new(x + 0.5 * step, z);
                    s.bay(c, mid, h, [step - 2.3, h + 3.6, h + 4.6], [2.3, 1.5], false);
                }
            }
        }
        let tall = if whole { 11. } else { 8. };
        for side in [-1., 1.] {
            let z = side * 27.;
            if whole {
                s.block(c, [0.5, z, 89., 2.], 0., tall);
                for i in 0..bays {
                    let x = west + 12. + step * i as f32;
                    s.block(DARK, [x, z + side * 1.02, 2., 0.2], 5., 8.6);
                }
            } else {
                s.broken(c, [0.5, z, 89., 2.], 0., tall);
            }
        }
        if whole {
            s.block(c, [east, 0., 2.4, 56.], 0., 12.);
            roofs(s, west);
        } else {
            s.broken(c, [east, 0., 2.4, 56.], 0., 9.);
            s.block(GRASS, [12., 0., 62., 12.], 0., 0.62);
            let heaps = [[4., -14., 40., 9.], [22., 14., 40., 9.]];
            for (i, at) in heaps.into_iter().enumerate() {
                let n = if parish { 14 } else { 36 };
                s.strewn(BROKEN, at, 0., n + i, if parish { 1. } else { 1.9 });
            }
        }
        front(s, west, phase);
    });
}

/// Domes over every bay, a higher roof along the nave and the great dome at the crossing.
fn roofs(s: &mut Site, west: f32) {
    for side in [-1., 1.] {
        s.block(LIMEWASH, [0.5, side * 20.4, 86., 15.], 13.7, 14.3);
        for i in 0..8 {
            let x = west + 7. + 10.6 * i as f32;
            for z in [14., 23.6] {
                s.dome_on(LIMEWASH, [x, side * z], 14.3, 3.6, 2.);
            }
        }
    }
    s.block(LIMEWASH, [0.5, 0., 86., 17.4], 16.6, 17.2);
    for i in [0, 1, 2, 3, 4, 7] {
        let x = west + 7. + 10.6 * i as f32;
        s.dome_on(LIMEWASH, [x, 0.], 17.2, 4.8, 2.6);
    }
    let x = west + 7. + 10.6 * 5.5;
    s.turn(LIMEWASH, [x, 0.], &[(7.6, 17.2), (7.6, 21.)]);
    s.dome_on(TILE, [x, 0.], 21., 7.6, 6.4);
    s.turn(LIMEWASH, [x, 0.], &[(1.4, 27.2), (1.4, 29.6), (0., 31.)]);
}

/// The front on the plaza, and behind it (from 1832) a parish church in the first two bays.
fn front(s: &mut Site, west: f32, phase: Option<&str>) {
    let c = if phase == Some("broken") {
        BROKEN
    } else {
        LIMEWASH
    };
    let top = if phase == Some("whole") { 17. } else { 15. };
    let x = west;
    // Three doors.
    for (z, w, h) in [(0., 3.8, 7.), (-13., 2.6, 5.), (13., 2.6, 5.)] {
        s.block(c, [x, z, 3., w], h, top - z.abs() * 0.22);
    }
    for (z, w) in [(-6.8, 9.8), (6.8, 9.8), (-18.6, 8.6), (18.6, 8.6)] {
        s.block(
            c,
            [x, z, 3., w],
            0.,
            top - if f32::abs(z) > 10. { 3.4 } else { 0. },
        );
    }
    for side in [-1., 1.] {
        for z in [3.2, 6.4, 9.8, 16.4, 20.4] {
            for (lo, hi) in [(0., 7.2), (7.8, 11.4)] {
                s.roundel(
                    c,
                    [x - 1.8, side * z],
                    &[(0.5, lo), (0.5, hi - 0.4), (0.7, hi)],
                );
            }
        }
    }
    s.block(c, [x - 0.4, 0., 3.4, 24.], 7.2, 7.8);
    if phase != Some("broken") {
        s.block(c, [x, 0., 2.6, 12.], top, top + 1.6);
        s.block(c, [x, 0., 2.6, 6.], top + 1.6, top + 3.2);
        s.figure(c, Vec2::new(x - 0.6, 0.), top + 3.2, 2.2);
    }
    for side in [-1., 1.] {
        let z = side * 25.2;
        let h = if phase == Some("whole") { 17. } else { 11. };
        s.block(c, [x + 1.6, z, 6.4, 5.6], 0., h);
        if phase == Some("whole") {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    s.block(c, [x + 1.6 + a * 2.2, z + b * 1.9, 1.4, 1.4], h, h + 4.);
                }
            }
            s.block(c, [x + 1.6, z, 6.4, 5.6], h + 4., h + 4.6);
            s.dome_on(TILE, [x + 1.6, z], h + 4.6, 2.6, 2.4);
        }
    }
    if phase == Some("parish") {
        let l = 19.;
        s.room(
            LIMEWASH,
            [x + 2.5 + 0.5 * l, 0., l, 29.],
            1.4,
            [0., 11.],
            [[3.8, 7.], [0.; 2], [0.; 2], [0.; 2]],
        );
        s.block(LIMEWASH, [x + 2.5 + 0.5 * l, 0., l, 29.], 11., 11.8);
        s.dome_on(LIMEWASH, [x + 12., 0.], 11.8, 6., 4.6);
        s.block(LIMEWASH, [x + 12., 0., 0.8, 0.8], 16., 18.);
    }
    // An arch over the main door.
    let ring = arch(3.8, 2., false, 5);
    s.relief(c, Vec3::new(x - 1.5, 7., 0.), Vec2::NEG_X, &ring, 0.3);
}
