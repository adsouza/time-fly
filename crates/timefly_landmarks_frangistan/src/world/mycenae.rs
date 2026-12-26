//! Mycenae (Argolid) monuments (ranks 1089–1092): the Lion Gate, Grave Circle A, the palace
//! megaron on the summit, and the Treasury of Atreus.
use super::*;

const CONGLOMERATE: Colour = [170, 150, 122];
const LIMESTONE: Colour = [196, 186, 164];
const RUBBLE: Colour = [150, 136, 114];
const PLASTER: Colour = [214, 196, 164];
const TIMBER: Colour = [104, 76, 52];
const EARTH: Colour = [150, 138, 96];
const HILL: Colour = [160, 146, 112];
const DARK: Colour = [48, 40, 34];
const STELE: Colour = [206, 198, 178];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "mycenae-lion-gate" => lion_gate(s),
        "mycenae-grave-circle-a" => grave_circle_a(s),
        "mycenae-palace" => palace(s),
        "mycenae-treasury-of-atreus" => treasury_of_atreus(s),
        _ => return None,
    }
    Some(())
}

fn lion_gate(s: &mut Site) {
    // +x runs along the wall (north-east); +z runs through the gate into the citadel.
    s.block(HILL, [0., 0., 32., 36.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin"));
    let wall = if ruined { 7. } else { 8. };
    s.with_finish(Finish::Stone, |s| {
        // The Cyclopean wall either side of the opening, and the bastion on the approach.
        s.block(CONGLOMERATE, [-9.5, 0., 13., 5.], 0.6, wall);
        s.block(CONGLOMERATE, [9.5, 0., 13., 5.], 0.6, wall);
        s.block(
            CONGLOMERATE,
            [-12., -9.5, 7., 15.],
            0.6,
            if ruined { 5. } else { 7.5 },
        );
        // Jambs, the lintel, and the relieving triangle with its two lions.
        s.block(CONGLOMERATE, [-2.2, 0., 1.4, 5.], 0.6, 3.7);
        s.block(CONGLOMERATE, [2.2, 0., 1.4, 5.], 0.6, 3.7);
        s.block(CONGLOMERATE, [0., 0., 5.4, 5.], 3.7, 4.6);
        s.block(CONGLOMERATE, [-3.5, 0., 2., 5.], 3.7, wall);
        s.block(CONGLOMERATE, [3.5, 0., 2., 5.], 3.7, wall);
    });
    s.taper(LIMESTONE, [0., -2.2, 3.6, 0.7], 4.6, 7.6, [0.3, 0.7]);
}

fn grave_circle_a(s: &mut Site) {
    s.block(HILL, [0., 0., 30., 30.], 0., 0.6);
    // The six shaft graves, each marked by stelae.
    for (x, z) in [
        (-6., -4.),
        (-2., 5.),
        (4., -6.),
        (6., 3.),
        (-7., 4.),
        (1., -1.),
    ] {
        s.block(STELE, [x, z, 0.5, 1.2], 0.6, 1.4);
    }
    if matches!(s.phase, Some("enclosure")) {
        // Brought inside the citadel about 1250 BCE: a double ring of upright slabs.
        s.with_finish(Finish::Stone, |s| {
            s.ring(LIMESTONE, Vec2::ZERO, [12.6, 14.], 0.6, 1.6);
        });
    } else {
        s.ring(EARTH, Vec2::ZERO, [12.6, 14.], 0., 0.9);
    }
}

fn palace(s: &mut Site) {
    // +x runs east from the Great Court to the throne room of the megaron.
    s.block(HILL, [0., 0., 70., 50.], 0., 0.6);
    // The terrace on the summit of the citadel.
    s.block(RUBBLE, [0., 0., 68., 48.], 0.6, 2.);
    if matches!(s.phase, Some("ruin")) {
        // Burnt about 1200 BCE: the walls' socles and the painted hearth's ring.
        s.block(RUBBLE, [10., -6.5, 34., 1.2], 2., 3.);
        s.block(RUBBLE, [10., 6.5, 34., 1.2], 2., 3.);
        s.block(PLASTER, [14., 0., 3.7, 3.7], 2., 2.3);
        return;
    }
    // The Great Court before the porch.
    s.block(PLASTER, [-16., 0., 15., 11.5], 2., 2.2);
    // Porch, vestibule and the domos with its hearth and four columns.
    s.block(PLASTER, [10., -6.5, 34., 1.2], 2., 8.);
    s.block(PLASTER, [10., 6.5, 34., 1.2], 2., 8.);
    s.block(PLASTER, [26.4, 0., 1.2, 14.], 2., 8.);
    s.block(TIMBER, [10., 0., 34., 14.], 8., 8.8);
    if s.near() {
        s.colonnade(TIMBER, [14., -3., 6.], 2., 8., 1, 0.6);
        s.colonnade(TIMBER, [14., 3., 6.], 2., 8., 1, 0.6);
        s.block(DARK, [14., 0., 3.7, 3.7], 2., 2.4);
        // Rooms of the palace round the court.
        s.block(RUBBLE, [-16., -16., 30., 12.], 2., 6.);
        s.block(RUBBLE, [-16., 16., 30., 12.], 2., 5.5);
    }
}

fn treasury_of_atreus(s: &mut Site) {
    // +x runs east up the dromos; the tholos lies at -x under its earth mound.
    s.block(HILL, [0., 0., 80., 34.], 0., 0.6);
    s.dome_on(EARTH, [-20., 0.], 0.6, 16., 13.6);
    s.with_finish(Finish::Stone, |s| {
        // The dromos, 36 m long and 6 m wide, its ashlar walls rising toward the façade.
        for (x, h) in [(-0.5, 10.), (11.5, 6.5), (23.5, 3.)] {
            s.block(CONGLOMERATE, [x, -4., 12., 2.], 0.6, h);
            s.block(CONGLOMERATE, [x, 4., 12., 2.], 0.6, h);
        }
        // The façade with its doorway and relieving triangle.
        s.block(CONGLOMERATE, [-6.5, 0., 2., 10.], 0.6, 10.5);
    });
    if s.near() {
        s.block(DARK, [-5.4, 0., 0.4, 2.7], 0.6, 6.0);
        s.taper(DARK, [-5.4, 0., 0.4, 3.], 6.4, 9.6, [0.4, 0.2]);
    }
}
