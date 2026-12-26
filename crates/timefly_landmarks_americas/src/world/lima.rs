//! Historic Lima and Callao landmarks from Huaca Pucllana to Fortaleza del Real Felipe.
use super::*;

const ADOBE: Colour = [196, 168, 126];
const ADOBE_DARK: Colour = [154, 126, 88];
const OCHRE: Colour = [218, 178, 78];
const INCA_RED: Colour = [164, 58, 48];
const STONE_WARM: Colour = [212, 200, 176];
const SLATE: Colour = [64, 70, 76];
const COPPER: Colour = [104, 134, 118];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "huaca-pucllana" => huaca_pucllana(s),
        "pachacamac-sanctuary" => pachacamac_sanctuary(s),
        "lima-cathedral" => lima_cathedral(s),
        "san-francisco-lima" => san_francisco_lima(s),
        "palacio-de-gobierno-lima" => palacio_de_gobierno_lima(s),
        "real-felipe-fortress" => real_felipe_fortress(s),
        "huaca-mateo-salado" => huaca_mateo_salado(s),
        "puente-de-piedra-lima" => puente_de_piedra_lima(s),
        _ => return None,
    }
    Some(())
}

pub(super) fn huaca_pucllana(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let wall = if ruin { ADOBE_DARK } else { ADOBE };
    // Seven-level stepped vertical-adobe pyramid complex (Lima culture, ~500 CE).
    let tiers: &[(f32, f32, f32, f32)] = if ruin {
        &[
            (126., 84., 0., 4.),
            (108., 70., 4., 8.),
            (88., 56., 8., 11.5),
            (66., 42., 11.5, 14.5),
            (46., 30., 14.5, 17.),
            (28., 18., 17., 19.),
        ]
    } else {
        &[
            (128., 86., 0., 4.),
            (110., 72., 4., 8.),
            (92., 58., 8., 11.5),
            (72., 46., 11.5, 15.),
            (54., 34., 15., 18.),
            (36., 22., 18., 20.5),
            (22., 14., 20.5, 22.),
        ]
    };
    for &(l, w, y0, y1) in tiers {
        s.block(wall, [0., 0., l, w], y0, y1);
    }
    // Lower ceremonial courtyard walls along the eastern flank.
    s.block(
        ADOBE_DARK,
        [52., 0., 16., 68.],
        0.,
        if ruin { 3. } else { 4.5 },
    );
    s.stairs([-42., 0., 28., 10.], 0., if ruin { 12. } else { 15. });
}

pub(super) fn pachacamac_sanctuary(s: &mut Site) {
    match s.phase {
        Some("inca") => {
            // Inca Temple of the Sun (crimson-painted terraced coastal adobe pyramid).
            s.block(INCA_RED, [0., 0., 142., 108.], 0., 5.);
            s.block(INCA_RED, [0., 0., 118., 88.], 5., 10.);
            s.block(INCA_RED, [0., 0., 94., 68.], 10., 15.);
            s.block(INCA_RED, [0., 0., 70., 48.], 15., 20.);
            s.block(ADOBE, [0., 0., 48., 30.], 20., 23.5);
            s.block(INCA_RED, [0., 0., 24., 16.], 23.5, 26.);
            s.stairs([0., -50., 16., 12.], 0., 10.);
        }
        Some("ruin") => {
            // Eroded post-1533 coastal adobe terraces overlooking the Pacific.
            s.block(ADOBE_DARK, [0., 0., 140., 106.], 0., 4.5);
            s.block(ADOBE_DARK, [0., 0., 112., 82.], 4.5, 9.);
            s.block(ADOBE, [0., 0., 84., 60.], 9., 13.5);
            s.block(ADOBE_DARK, [-6., 4., 56., 38.], 13.5, 17.5);
            s.block(ADOBE, [-8., 4., 32., 20.], 17.5, 20.);
        }
        _ => {
            // Early Lima/Wari Old Temple & Painted Temple stepped adobe platform.
            s.block(ADOBE, [0., 0., 130., 98.], 0., 4.5);
            s.block(ADOBE, [0., 0., 100., 74.], 4.5, 9.);
            s.block(OCHRE, [0., 0., 70., 50.], 9., 13.5);
            s.block(ADOBE, [0., 0., 42., 28.], 13.5, 18.);
            s.stairs([-48., 0., 18., 12.], 0., 9.);
        }
    }
}

pub(super) fn lima_cathedral(s: &mut Site) {
    if s.phase == Some("early") {
        // Early 1535 adobe-and-stone parish church on the Plaza Mayor.
        s.block(ADOBE, [0., 0., 68., 34.], 0., 11.);
        s.taper(TILE, [0., 0., 70., 36.], 11., 16., [64., 4.]);
        s.block(STONE_WARM, [-30., 11., 7., 7.], 11., 18.);
        return;
    }
    // Renaissance/Baroque Cathedral of Lima (1622): wide stone retablo facade,
    // twin symmetrical bell towers, and vaulted nave.
    s.block(STONE_WARM, [0., 0., 84., 48.], 0., 18.);
    s.block(PALE, [-38., 0., 10., 46.], 0., 21.);
    // Twin west bell towers rising to 44 m.
    for z in [-19., 19.] {
        s.block(PALE, [-39., z, 11., 11.], 0., 31.);
        s.block(STONE_WARM, [-39., z, 9.5, 9.5], 31., 38.);
        s.turn(
            COPPER,
            [-39., z],
            &[(4.4, 38.), (4.0, 41.), (1.8, 43.), (0., 44.)],
        );
    }
    // Central crossing dome.
    s.turn(STONE_WARM, [8., 0.], &[(9.5, 18.), (9.0, 23.), (0., 23.)]);
    s.turn(
        COPPER,
        [8., 0.],
        &[(8.5, 23.), (7.4, 27.), (4.2, 30.), (0., 31.2)],
    );
    s.stairs([-45., 0., 5., 26.], 0., 1.8);
}

pub(super) fn san_francisco_lima(s: &mut Site) {
    // Ochre-yellow Baroque Basilica and Convent of San Francisco (1672).
    // Main church on the west side with carved stone portal and twin bell towers.
    s.block(OCHRE, [-18., 18., 64., 32.], 0., 16.);
    s.block(STONE_WARM, [-50., 18., 4., 16.], 0., 19.);
    for z in [5., 31.] {
        s.block(OCHRE, [-46., z, 9., 9.], 0., 26.);
        s.block(WHITE, [-46., z, 7.6, 7.6], 26., 31.5);
        s.turn(
            COPPER,
            [-46., z],
            &[(3.4, 31.5), (2.9, 34.), (1.2, 35.4), (0., 36.)],
        );
    }
    s.turn(OCHRE, [-4., 18.], &[(8., 16.), (7.6, 21.), (0., 21.)]);
    s.turn(
        COPPER,
        [-4., 18.],
        &[(7.2, 21.), (5.8, 25.), (2.5, 27.5), (0., 28.5)],
    );
    // Cloister quadrangle wrapping north of the church.
    s.block(OCHRE, [16., -20., 68., 12.], 0., 11.);
    s.block(OCHRE, [16., -42., 68., 10.], 0., 11.);
    s.block(OCHRE, [-12., -31., 12., 32.], 0., 11.);
    s.block(OCHRE, [44., -31., 12., 32.], 0., 11.);
    s.block(GRASS, [16., -31., 42., 18.], 0., 0.6);
}

pub(super) fn palacio_de_gobierno_lima(s: &mut Site) {
    if s.phase == Some("viceregal") {
        // Viceregal Casa de Pizarro courtyard palace (1535).
        s.block(ADOBE, [0., -28., 96., 16.], 0., 11.);
        s.block(ADOBE, [0., 28., 96., 16.], 0., 11.);
        s.block(ADOBE, [-40., 0., 16., 56.], 0., 11.);
        s.block(ADOBE, [40., 0., 16., 56.], 0., 11.);
        s.taper(TILE, [0., -28., 98., 18.], 11., 15., [92., 4.]);
        s.block(GRASS, [0., 0., 64., 40.], 0., 0.6);
        return;
    }
    // Neo-Baroque French-academic Government Palace (1938) with cour d'honneur.
    s.block(PALE, [0., -10., 104., 48.], 0., 14.);
    s.block(STONE_WARM, [0., -10., 106., 50.], 14., 15.5);
    s.taper(SLATE, [0., -10., 102., 46.], 15.5, 20., [92., 36.]);
    // Flanking south pavilions framing the Plaza Mayor forecourt.
    for x in [-42., 42.] {
        s.block(PALE, [x, 26., 24., 26.], 0., 16.);
        s.taper(SLATE, [x, 26., 23., 25.], 16., 22., [14., 16.]);
    }
    // Central entrance pediment pavilion.
    s.block(STONE_WARM, [0., 16., 28., 12.], 0., 18.);
    s.taper(SLATE, [0., 16., 24., 10.], 18., 24., [16., 4.]);
    s.colonnade(WHITE, [0., 22.5, 22.], 0., 14., 6, 1.0);
}

pub(super) fn real_felipe_fortress(s: &mut Site) {
    // Callao's pentagonal star fortress (1774): outer rampart ring, five corner
    // bastions, Governor's House, and the cylindrical Torreón del Rey / de la Reina.
    s.turn(
        STONE_WARM,
        [0., 0.],
        &[(84., 0.), (82., 7.5), (72., 7.5), (72., 0.)],
    );
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        let (x, z) = (a.cos() * 84., a.sin() * 84.);
        s.turn(STONE_WARM, [x, z], &[(22., 0.), (20., 8.5), (0., 8.5)]);
        s.turn(ADOBE_DARK, [x, z], &[(16., 8.5), (14., 10.), (0., 10.)]);
    }
    // Central parade ground.
    s.turn(GRASS, [0., 0.], &[(68., 0.), (68., 0.6), (0., 0.6)]);
    // Casa del Gobernador.
    s.block(PALE, [0., -22., 34., 18.], 0., 10.);
    s.taper(TILE, [0., -22., 35., 19.], 10., 13., [28., 4.]);
    // Torreón del Rey (west) and Torreón de la Reina (east).
    for x in [-42., 42.] {
        s.turn(
            STONE_WARM,
            [x, 12.],
            &[(13., 0.), (12., 16.), (13., 17.), (0., 17.)],
        );
        s.turn(ADOBE, [x, 12.], &[(8., 17.), (7.5, 22.), (0., 22.)]);
    }
}

pub(super) fn huaca_mateo_salado(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let wall = if ruin { ADOBE_DARK } else { ADOBE };
    // Ichma/Inca stepped mud-brick pyramid complex in Maranga.
    s.block(wall, [-18., 0., 82., 68.], 0., if ruin { 5. } else { 6. });
    s.block(
        wall,
        [-18., 0., 60., 48.],
        if ruin { 5. } else { 6. },
        if ruin { 10. } else { 12. },
    );
    s.block(
        wall,
        [-18., 0., 36., 28.],
        if ruin { 10. } else { 12. },
        if ruin { 15. } else { 18. },
    );
    // Secondary eastern platform mound.
    s.block(
        ADOBE_DARK,
        [38., 6., 38., 42.],
        0.,
        if ruin { 7. } else { 9. },
    );
    s.block(
        wall,
        [38., 6., 22., 26.],
        if ruin { 7. } else { 9. },
        if ruin { 11. } else { 13.5 },
    );
}

pub(super) fn puente_de_piedra_lima(s: &mut Site) {
    // Historic 6-arch ashlar stone bridge across the Rímac River (1610).
    s.block(STONE_WARM, [0., 0., 94., 12.], 5.5, 8.2);
    // Low stone parapets along both sides.
    s.block(PALE, [0., -5.6, 94., 0.8], 8.2, 9.8);
    s.block(PALE, [0., 5.6, 94., 0.8], 8.2, 9.8);
    // Five river piers with triangular cutwaters supporting the six spans.
    for x in [-30., -15., 0., 15., 30.] {
        s.block(STONE_WARM, [x, 0., 3.8, 13.2], 0., 6.0);
        s.taper(STONE_WARM, [x, -7.2, 3.6, 2.2], 0., 6.0, [0.4, 0.4]);
        s.taper(STONE_WARM, [x, 7.2, 3.6, 2.2], 0., 6.0, [0.4, 0.4]);
    }
    // Stone abutments on both banks.
    for x in [-43., 43.] {
        s.block(STONE_WARM, [x, 0., 10., 14.], 0., 6.5);
    }
}
