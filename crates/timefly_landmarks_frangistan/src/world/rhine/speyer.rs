//! Speyer cathedral, where eight emperors and kings lie: the longest church of its time, and the first big
//! one with stone vaults from end to end. Fire and gunpowder took its western half in 1689. `+x` is the
//! altar.
use super::*;

const STONE: Colour = [190, 142, 112];
const LOOK: Look = Look {
    stone: STONE,
    inside: [214, 188, 156],
    roof: COPPER,
    pane: PANE,
    glass: CLEAR,
    pointed: false,
    pictures: false,
};
const NAVE: Church = Church {
    look: LOOK,
    west: -52.,
    bay: 6.5,
    bays: 12,
    cross: 14.,
    arm: 27.5,
    wing: 0.,
    choir: 2,
    nave: 7.4,
    side: 18.4,
    chevet: 8.4,
    arcade: 14.,
    aisle: 15.4,
    sill: 19.4,
    wall: 32.6,
    vault: 33.,
    ridge: 40.,
    facets: 9,
    chapel: 0.,
    flying: 0,
    gallery: false,
    outer: None,
};

pub(super) fn cathedral(s: &mut Site) {
    let burnt = s.phase == Some("burnt");
    s.with_finish(Finish::Stone, |s| {
        if burnt {
            // The five bays nearest the altar still had a roof.
            Church {
                west: -13.,
                bays: 6,
                ..NAVE
            }
            .build(s);
            stumps(s);
            closing_wall(s, -13.5);
        } else {
            NAVE.build(s);
        }
        dwarf_gallery(s, if burnt { -13. } else { NAVE.west });
        east_towers(s);
        octagon(s, 33., [0., 40.], 7.2);
        match s.phase {
            Some("burnt") => {}
            Some("baroque") => {
                low_front(s);
                closing_wall(s, NAVE.west - 0.5);
            }
            _ => west_work(s),
        }
    });
}

/// The row of small arches under the eaves that runs right round the church.
fn dwarf_gallery(s: &mut Site, west: f32) {
    let step = if s.full() {
        2.1
    } else if s.near() {
        4.2
    } else {
        return;
    };
    let y = NAVE.wall - 3.6;
    let out = NAVE.nave + 0.66;
    for side in [-1., 1.] {
        let n = ((26. - west) / step) as usize;
        for i in 0..n {
            let at = Vec3::new(west + (i as f32 + 0.5) * step, y, side * out);
            s.light(DARK, at, Vec2::new(0., side), [0.7 * step, 2.5], false);
        }
    }
    let e = NAVE.stops()[2];
    let n = s.steps(13, 7, 0);
    for i in 0..n {
        let v = Vec2::from_angle(PI * ((i as f32 + 0.5) / n as f32 - 0.5));
        let at = point(Vec2::new(e, 0.) + v * (NAVE.nave + 0.9), 21.);
        s.light(DARK, at, v, [1.1, 2.4], false);
    }
}

fn tall_tower(s: &mut Site, p: Vec2, [half, wall, tip]: [f32; 3]) {
    s.block(STONE, [p.x, p.y, 2. * half, 2. * half], 0., wall);
    for y in [18., 27., 36., 44.] {
        if y + 6. < wall {
            s.louvres(p, half, [2., 1.5, y, 5.], false);
            if s.near() {
                let w = 2. * half + 0.5;
                s.block(tone(STONE, 16), [p.x, p.y, w, w], y - 1.6, y - 1.);
            }
        }
    }
    // A gable on each side and a roof of four slanting faces between them.
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let a = point(p + out * half + out.perp() * half, wall);
        let b = point(p + out * half - out.perp() * half, wall);
        let top = point(p + out * half, wall + 1.3 * half);
        face(s.m.part(STONE), &[a, b, top], point(out, 0.));
    }
    s.taper(
        SLATE,
        [p.x, p.y, 2. * half, 2. * half],
        wall,
        tip,
        [0.2, 0.2],
    );
}

fn east_towers(s: &mut Site) {
    for side in [-1., 1.] {
        tall_tower(s, Vec2::new(46., side * 13.), [4.3, 54., 71.2]);
    }
}

/// An eight-sided tower with a round gallery of arches and a dome, its foot hidden in the roofs.
fn octagon(s: &mut Site, x: f32, [_, lo]: [f32; 2], r: f32) {
    let p = Vec2::new(x, 0.);
    s.post(STONE, p, &[(r, lo - 9.), (r, lo + 7.)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
        for u in [-0.22, 0.22] {
            let at = p + v * r * (PI / 8.).cos() + v.perp() * u * r;
            s.light(DARK, point(at, lo + 2.6), v, [0.24 * r, 3.2], false);
        }
    }
    s.post(
        COPPER,
        p,
        &[
            (r + 0.5, lo + 7.),
            (0.86 * r, lo + 10.6),
            (0.5 * r, lo + 13.2),
            (0.16 * r, lo + 14.2),
            (0.16 * r, lo + 16.4),
            (0., lo + 18.4),
        ],
        8,
    );
}

fn west_work(s: &mut Site) {
    let x = -58.;
    let old = s.phase == Some("salian");
    let stripe = if old { STONE } else { [220, 200, 160] };
    s.block(STONE, [x, 0., 13., 38.], 0., 27.);
    let front = x - 6.5;
    if !old && s.near() {
        // Hübsch's front of 1858 has bands of yellow and red.
        for i in 0..9 {
            let y = 1.6 + 2.8 * i as f32;
            s.block(stripe, [front - 0.1, 0., 0.3, 38.], y, y + 1.2);
        }
    }
    s.taper(COPPER, [x, 0., 13.4, 38.6], 27., 33., [0.4, 30.]);
    s.block(STONE, [x, 0., 13.2, 13.], 27., 34.);
    s.taper(COPPER, [x, 0., 13.6, 13.4], 34., 40., [13.6, 0.3]);
    let out = Vec2::NEG_X;
    for (z, w, h) in [(0., 4.6, 9.), (-12., 3., 6.4), (12., 3., 6.4)] {
        s.light(
            tone(STONE, -24),
            Vec3::new(front - 0.3, LOW, z),
            out,
            [1.5 * w, 1.24 * h],
            false,
        );
        s.light(DARK, Vec3::new(front - 0.36, LOW, z), out, [w, h], false);
    }
    s.round_window(STONE, CLEAR, Vec3::new(front - 0.3, 20., 0.), out, 3.4);
    let n = s.steps(14, 10, 0);
    for i in 0..n {
        let z = 36. * ((i as f32 + 0.5) / n as f32 - 0.5);
        if z.abs() > 5. {
            s.light(
                DARK,
                Vec3::new(front - 0.3, 22.8, z),
                out,
                [1.6, 2.6],
                false,
            );
        }
    }
    octagon(s, x, [0., 39.], 6.6);
    for side in [-1., 1.] {
        tall_tower(s, Vec2::new(-46., side * 13.), [4., 50., 65.6]);
    }
}

/// A wall across the nave at `x`, from the floor to the ridge of the roof.
fn closing_wall(s: &mut Site, x: f32) {
    let half = NAVE.nave + 0.65;
    s.block(STONE, [x, 0., 1., 2. * NAVE.side], 0., NAVE.aisle);
    s.block(STONE, [x, 0., 1., 2. * half], 0., NAVE.wall);
    s.roof_end(STONE, x, half, [NAVE.wall, NAVE.ridge], 1.);
    for z in [-3., 3.] {
        let at = Vec3::new(x - 0.5, 25., z);
        s.light(PANE, at, Vec2::NEG_X, [1.8, 5.], false);
    }
}

/// The plain front of 1778, all that there was money for.
fn low_front(s: &mut Site) {
    let x = -56.;
    s.block(STONE, [x, 0., 9., 36.], 0., 16.);
    s.block(STONE, [x, 0., 9.2, 14.], 16., 24.);
    s.taper(SLATE, [x, 0., 9.6, 14.6], 24., 30., [5., 5.]);
    for z in [-15., 15.] {
        s.taper(STONE, [x, z, 5., 5.], 16., 22., [1.6, 1.6]);
    }
    for z in [-12., 0., 12.] {
        let h = if z == 0. { 9. } else { 6. };
        s.light(
            DARK,
            Vec3::new(x - 4.5, LOW, z),
            Vec2::NEG_X,
            [4., h],
            false,
        );
    }
}

/// Broken piers and walls where the nave had been, and what was left of the west towers.
fn stumps(s: &mut Site) {
    s.block(TURF, [-39., 0., 52., 37.], 0., LOW);
    for i in 0..6 {
        let x = -52. + 6.5 * i as f32;
        for side in [-1., 1.] {
            let t = ((i * 5 + if side > 0. { 2 } else { 0 }) % 7) as f32 / 7.;
            s.block(STONE, [x, side * 7.4, 2.4, 2.2], 0., 2. + 12. * t);
            s.block(
                STONE,
                [x + 2., side * 18.4, 5.6, 1.4],
                0.,
                3. + 9. * (1. - t),
            );
        }
    }
    s.block(STONE, [-58., 0., 11., 37.], 0., 9.);
    s.block(STONE, [-58., -10., 9., 15.], 9., 19.);
    s.block(STONE, [-60., 12., 5., 9.], 9., 25.);
    s.light(
        DARK,
        Vec3::new(-63.5, LOW, 0.),
        Vec2::NEG_X,
        [4.6, 7.6],
        false,
    );
}
