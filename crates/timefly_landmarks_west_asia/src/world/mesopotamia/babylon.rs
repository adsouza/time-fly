//! Historic Babylon monuments (ranks 1054–1058):
//! Etemenanki Ziggurat, Esagila Temple, Ishtar Gate & Processional Way,
//! Southern Palace of Nebuchadnezzar II, and the Greek Theatre of Babylon.
use super::*;

const MUD_BRICK: Colour = [194, 162, 118];
const MUD_DARK: Colour = [148, 118, 82];
const BAKED_BRICK: Colour = [178, 130, 88];
const GLAZE_BLUE: Colour = [28, 78, 152];
const GLAZE_GOLD: Colour = [214, 174, 86];
const TERRACE_GREEN: Colour = [64, 108, 58];
const WHITEWASH: Colour = [232, 224, 206];
const SAND: Colour = [198, 174, 134];
const BITUMEN: Colour = [56, 50, 44];
const PAVING: Colour = [210, 198, 174];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "babylon-etemenanki" => etemenanki(s),
        "babylon-esagila" => esagila(s),
        "babylon-ishtar-gate" => ishtar_gate(s),
        "babylon-southern-palace" => southern_palace(s),
        "babylon-greek-theatre" => greek_theatre(s),
        _ => return None,
    }
    Some(())
}

fn court_walls(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y0: f32, h: f32, t: f32) {
    let hl = l * 0.5 - t * 0.5;
    let hw = w * 0.5 - t * 0.5;
    s.block(c, [x, z - hw, l, t], y0, y0 + h);
    s.block(c, [x, z + hw, l, t], y0, y0 + h);
    s.block(c, [x - hl, z, t, w], y0, y0 + h);
    s.block(c, [x + hl, z, t, w], y0, y0 + h);
}

fn etemenanki(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 168., 168.], 0., 1.0);
            court_walls(s, MUD_DARK, [0., 0., 156., 156.], 1.0, 2.8, 5.0);
            // Low perimeter rim surrounding the dismantled square foundation pit.
            court_walls(s, MUD_BRICK, [0., 0., 96., 96.], 1.0, 5.0, 11.0);
            s.block(BITUMEN, [0., 0., 70., 70.], 1.0, 1.5);
        }
        Some("kassite") => {
            s.block(SAND, [0., 0., 168., 168.], 0., 0.8);
            court_walls(s, MUD_BRICK, [0., 0., 156., 156.], 0.8, 7.5, 4.5);
            s.taper(BAKED_BRICK, [0., 0., 88., 88.], 0.8, 17.0, [80., 80.]);
            s.taper(MUD_BRICK, [0., 0., 72., 72.], 17.0, 28.0, [64., 64.]);
            s.taper(MUD_DARK, [0., 0., 56., 56.], 28.0, 35.5, [48., 48.]);
            s.taper(MUD_BRICK, [0., 0., 38., 38.], 35.5, 41.0, [32., 32.]);
            s.block(WHITEWASH, [0., 0., 22., 22.], 41.0, 46.0);
            // Triple frontal stairway approaching the first terrace.
            s.block(BAKED_BRICK, [0., 56., 10., 30.], 0.8, 16.5);
            if s.near() {
                s.block(BAKED_BRICK, [-32., 48., 8., 18.], 0.8, 14.0);
                s.block(BAKED_BRICK, [32., 48., 8., 18.], 0.8, 14.0);
            }
        }
        _ => {
            // Neo-Babylonian 7-tier Etemenanki crowned by the blue-glazed shrine of Marduk.
            s.block(SAND, [0., 0., 172., 172.], 0., 0.8);
            court_walls(s, BAKED_BRICK, [0., 0., 160., 160.], 0.8, 9.5, 5.2);
            // Gateways on the south and east faces.
            s.block(MUD_BRICK, [0., 79., 26., 10.], 0.8, 12.5);
            s.block(MUD_BRICK, [79., 0., 10., 26.], 0.8, 12.5);
            let tiers: [(f32, f32, f32, f32, Colour); 6] = [
                (92., 84., 0.8, 33.0, BAKED_BRICK),
                (78., 72., 33.0, 51.0, MUD_DARK),
                (66., 60., 51.0, 61.0, MUD_BRICK),
                (54., 49., 61.0, 69.0, BAKED_BRICK),
                (44., 39., 69.0, 75.0, GLAZE_GOLD),
                (34., 30., 75.0, 81.0, WHITEWASH),
            ];
            for (b, t, y0, y1, c) in tiers {
                s.taper(c, [0., 0., b, b], y0, y1, [t, t]);
            }
            // Blue-glazed brick summit shrine of Marduk.
            s.block(GLAZE_BLUE, [0., 0., 24., 22.], 81.0, 91.0);
            // Triple processional stairways.
            s.block(BAKED_BRICK, [0., 61., 11., 34.], 0.8, 32.0);
            if s.near() {
                s.block(BAKED_BRICK, [-34., 52., 8., 22.], 0.8, 22.0);
                s.block(BAKED_BRICK, [34., 52., 8., 22.], 0.8, 22.0);
                s.block(GLAZE_GOLD, [0., 11.4, 24.4, 1.0], 89.2, 91.0);
                s.block(GLAZE_GOLD, [0., -11.4, 24.4, 1.0], 89.2, 91.0);
            }
        }
    }
}

fn esagila(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 120., 102.], 0., 1.0);
            s.taper(MUD_DARK, [0., 0., 96., 82.], 1.0, 5.0, [58., 48.]);
        }
        Some("oldbab") => {
            s.block(SAND, [0., 0., 122., 102.], 0., 0.8);
            court_walls(s, MUD_BRICK, [0., 0., 110., 92.], 0.8, 8.5, 4.5);
            s.block(MUD_BRICK, [-24., 0., 36., 58.], 0.8, 15.0);
            s.block(BAKED_BRICK, [34., 0., 18., 30.], 0.8, 11.5);
            if s.near() {
                for z in [-30., -15., 0., 15., 30.] {
                    s.block(MUD_DARK, [-55.4, z, 2.2, 4.0], 0.8, 8.6);
                }
            }
        }
        _ => {
            // Grand Neo-Babylonian double-court sanctuary of Marduk.
            s.block(SAND, [0., 0., 124., 104.], 0., 0.8);
            court_walls(s, BAKED_BRICK, [-24., 0., 68., 92.], 0.8, 12.0, 5.0);
            court_walls(s, BAKED_BRICK, [34., 0., 52., 84.], 0.8, 10.5, 4.5);
            // Inner cella of Marduk & monumental east gateway towers.
            s.block(MUD_BRICK, [-36., 0., 34., 62.], 0.8, 22.0);
            s.block(BAKED_BRICK, [56., -12., 10., 14.], 0.8, 16.0);
            s.block(BAKED_BRICK, [56., 12., 10., 14.], 0.8, 16.0);
            if s.near() {
                s.block(GLAZE_BLUE, [-18.5, 0., 1.2, 18.], 0.8, 16.0);
                s.block(GLAZE_GOLD, [-36., 0., 35., 63.], 20.8, 22.0);
            }
        }
    }
}

fn ishtar_gate(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(PAVING, [0., 0., 22., 168.], 0., 0.6);
            s.block(BAKED_BRICK, [-12., -10., 8., 22.], 0.6, 4.5);
            s.block(BAKED_BRICK, [12., -10., 8., 22.], 0.6, 4.5);
            s.block(MUD_DARK, [-16., 32., 4., 86.], 0.6, 2.8);
            s.block(MUD_DARK, [16., 32., 4., 86.], 0.6, 2.8);
        }
        Some("modern") => {
            // Modern half-scale blue-glazed reconstruction at Babylon.
            s.block(PAVING, [0., 0., 24., 164.], 0., 0.6);
            s.block(GLAZE_BLUE, [-11.5, -16., 9.5, 16.], 0.6, 12.0);
            s.block(GLAZE_BLUE, [11.5, -16., 9.5, 16.], 0.6, 12.0);
            s.block(GLAZE_BLUE, [0., -16., 14., 8.], 6.5, 10.6);
            if s.near() {
                s.block(GLAZE_GOLD, [-11.5, -16., 9.8, 16.4], 10.9, 11.8);
                s.block(GLAZE_GOLD, [11.5, -16., 9.8, 16.4], 10.9, 11.8);
            }
        }
        _ => {
            // Cobalt-blue glazed double-gate towers & lion-frieze Processional Way.
            s.block(PAVING, [0., 0., 24., 172.], 0., 0.6);
            // Outer north towers and inner south towers framing the vaulted gate passage.
            for z in [-44., -16.] {
                s.block(GLAZE_BLUE, [-12.5, z, 11., 18.], 0.6, 15.0);
                s.block(GLAZE_BLUE, [12.5, z, 11., 18.], 0.6, 15.0);
                s.block(GLAZE_BLUE, [0., z, 14., 10.], 8.0, 12.8);
            }
            // Flanking Processional Way walls with ochre/gold glazed relief bands.
            for x in [-16.0, 16.0] {
                s.block(GLAZE_BLUE, [x, 38., 4.2, 88.], 0.6, 9.5);
                s.block(GLAZE_GOLD, [x, 38., 4.5, 88.], 2.2, 3.6);
            }
            if s.full() {
                for z in [-52., -44., -36., -24., -16., -8.] {
                    s.block(GLAZE_GOLD, [-12.5, z, 11.4, 2.2], 14.0, 15.0);
                    s.block(GLAZE_GOLD, [12.5, z, 11.4, 2.2], 14.0, 15.0);
                }
            }
        }
    }
}

fn southern_palace(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 208., 140.], 0., 0.8);
            court_walls(s, MUD_DARK, [0., 0., 196., 128.], 0.8, 3.2, 4.5);
            for x in [-60., -15., 35.] {
                s.block(MUD_DARK, [x, 0., 4.0, 108.], 0.8, 4.2);
            }
            s.block(BAKED_BRICK, [10., -28., 46., 24.], 0.8, 5.0);
        }
        Some("modern") => {
            s.block(SAND, [0., 0., 208., 140.], 0., 0.8);
            court_walls(s, BAKED_BRICK, [0., 0., 196., 128.], 0.8, 9.5, 4.8);
            for x in [-62., -18., 28., 66.] {
                s.block(BAKED_BRICK, [x, 0., 4.2, 116.], 0.8, 9.0);
            }
            // Reconstructed Throne Room hall.
            s.block(BAKED_BRICK, [6., -26., 54., 26.], 0.8, 13.0);
        }
        _ => {
            // Neo-Babylonian Southern Palace: five courtyards, blue Throne Room, terrace gardens.
            s.block(SAND, [0., 0., 212., 142.], 0., 0.8);
            court_walls(s, BAKED_BRICK, [0., 0., 200., 130.], 0.8, 12.0, 5.0);
            for x in [-64., -24., 18., 58.] {
                s.block(MUD_BRICK, [x, 0., 4.2, 118.], 0.8, 10.5);
            }
            // Grand Throne Room wing with cobalt-blue glazed southern court facade.
            s.block(BAKED_BRICK, [-2., -24., 56., 28.], 0.8, 20.0);
            s.block(GLAZE_BLUE, [-2., -9.6, 48., 1.4], 0.8, 16.5);
            if s.near() {
                s.block(GLAZE_GOLD, [-2., -9.2, 48.2, 0.8], 13.5, 14.8);
            }
            // Stepped vaulted terrace garden at the western corner.
            s.taper(BAKED_BRICK, [-82., -38., 32., 38.], 0.8, 10.0, [26., 32.]);
            s.block(TERRACE_GREEN, [-82., -38., 24., 30.], 10.0, 12.6);
            s.taper(BAKED_BRICK, [-82., -38., 18., 22.], 12.6, 16.5, [14., 18.]);
            s.block(TERRACE_GREEN, [-82., -38., 12., 16.], 16.5, 18.8);
        }
    }
}

fn cavea_arc(s: &mut Site, c: Colour, centre: Vec2, r_in: f32, r_out: f32, lo: f32, hi: f32) {
    let n = s.steps(16, 10, 6);
    for i in 0..n {
        let a0 = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / n as f32;
        let a1 = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * (i + 1) as f32 / n as f32;
        let a = Vec2::from_angle(a0);
        let b = Vec2::from_angle(a1);
        let wedge = [a * r_in, a * r_out, b * r_out, b * r_in].map(|p| centre + p);
        s.polygon(c, &wedge, lo, hi);
    }
}

fn greek_theatre(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 102., 88.], 0., 0.8);
            s.ring(MUD_DARK, Vec2::new(-14., 0.), [16., 28.], 0.8, 4.0);
            s.block(MUD_DARK, [10., 0., 8., 50.], 0.8, 3.0);
        }
        _ => {
            // Hellenistic mud-brick theatre & adjoining colonnaded palaestra courtyard.
            s.block(SAND, [0., 0., 104., 90.], 0., 0.8);
            // Stepped semicircular cavea built facing east toward the skene stage.
            for (r, h, c) in [
                (32., 9.8, BAKED_BRICK),
                (26., 7.0, MUD_BRICK),
                (20., 4.2, PAVING),
            ] {
                cavea_arc(s, c, Vec2::new(-16., 0.), r - 6.0, r, 0.8, h);
            }
            // Orchestra floor and skene stage building.
            s.turn(PAVING, [-16., 0.], &[(14.0, 0.8), (14.0, 1.3), (0.0, 1.3)]);
            s.block(WHITEWASH, [4., 0., 12., 56.], 0.8, 12.0);
            // Adjoining palaestra courtyard east of the skene.
            court_walls(s, BAKED_BRICK, [30., 0., 36., 58.], 0.8, 6.2, 3.8);
        }
    }
}
