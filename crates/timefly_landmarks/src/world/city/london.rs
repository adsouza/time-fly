use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "110-the-queens-walk" => {
            s.drum(GLASS, [0., 0., 45., 39.], 0., 19.);
            s.drum(GLASS, [4., 0., 43., 37.], 19., 34.);
            s.drum(GLASS, [9., 0., 39., 35.], 34., 45.);
        }
        "abbey-road" => {
            s.block(TILE, [0., 0., 16., 47.], 0., 0.7);
            s.zebra();
        }
        "adelphi-theatre" => {
            s.masonry(PALE, [0., 0., 20., 44.], 0., 19.);
            s.block(DARK, [0., 23., 21., 3.], 5., 7.);
            s.block(GOLD, [0., 23., 4., 2.], 7., 18.);
        }
        "albert-memorial" => {
            s.stairs([0., 0., 22., 19.], 0., 4.);
            s.belfry(GOLD, [5., 4., 2., 2.], 4., 28.);
            s.belfry(GOLD, [-5., 4., 2., 2.], 4., 28.);
            s.belfry(GOLD, [5., -4., 2., 2.], 4., 28.);
            s.belfry(GOLD, [-5., -4., 2., 2.], 4., 28.);
            s.statue(GOLD, [0., 0., 5., 5.], 4., 12.);
            s.shard(GOLD, [0., 0., 14., 14.], 18., 54.);
            s.block(STONE, [0., 0., 13., 13.], 16., 18.);
        }
        "aldwych-theatre" => {
            s.masonry(PALE, [0., 0., 27., 43.], 0., 23.);
            s.portico(WHITE, [0., 23., 19., 4.], 0., 19.);
            s.rotunda(TILE, [10., 19., 5., 5.], 22., 29.);
            s.rotunda(TILE, [-10., 19., 5., 5.], 22., 29.);
        }
        "apple-covent-garden" => {
            s.masonry(BRICK, [0., 0., 35., 27.], 0., 17.);
            s.gate(SAND, [10., 14., 9., 3.], 0., 9.);
            s.gate(SAND, [-10., 14., 9., 3.], 0., 9.);
            s.gate(SAND, [0., 14., 9., 3.], 0., 9.);
        }
        "apple-regent-street" => {
            s.masonry(WHITE, [0., 0., 32., 36.], 0., 23.);
            s.portico(PALE, [0., 18., 29., 4.], 0., 22.);
            s.curtain(GLASS, [0., 21., 25., 2.], 0., 7.);
        }
        "battersea-power-station" => {
            s.masonry(BRICK, [0., 0., 152., 166.], 0., 41.);
            s.masonry(BRICK, [0., 0., 65., 161.], 0., 55.);
            s.chimney();
        }
        "british-museum" => british_museum(s),
        "bt-tower" => {
            s.drum(METAL, [0., 0., 15., 15.], 0., 110.);
            s.drum(GLASS, [0., 0., 23., 23.], 110., 158.);
            s.needle(METAL, [0., 0., 7., 10.], 158., 189.);
        }
        "buckingham-palace" => {
            s.masonry(PALE, [42., 0., 24., 99.], 0., 22.);
            s.masonry(PALE, [-42., 0., 24., 99.], 0., 22.);
            s.masonry(PALE, [0., 43., 108., 22.], 0., 25.);
            s.masonry(SAND, [0., -43., 102., 22.], 0., 21.);
            s.portico(WHITE, [0., 56., 28., 6.], 0., 26.);
        }
        "eventim-apollo" => {
            s.masonry(BRICK, [0., 0., 49., 54.], 0., 22.);
            s.drum(SAND, [0., 25., 32., 16.], 0., 16.);
            s.block(RED, [0., 33., 32., 3.], 5., 7.);
        }
        "kensington-palace" => {
            s.pitched(BRICK, [36., 0., 18., 76.], 22.);
            s.pitched(BRICK, [-36., 0., 18., 76.], 22.);
            s.pitched(BRICK, [0., 25., 73., 26.], 25.);
            s.masonry(BRICK, [0., -24., 41., 24.], 0., 21.);
            s.lawn(GRASS, [0., 64., 58., 37.], 0., 1.);
        }
        "kings-cross-station" => {
            s.barrel(METAL, [17., -5., 33., 206.], 5., 25.);
            s.barrel(METAL, [-17., -5., 33., 206.], 5., 25.);
            s.masonry(BRICK, [17., 96., 34., 9.], 0., 19.);
            s.masonry(BRICK, [-17., 96., 34., 9.], 0., 19.);
            s.dial(SAND, [0., 96., 8., 8.], 0., 37.);
            s.vault(GLASS, [-49., 55., 49., 70.], 2., 18.);
        }
        "marble-arch" => {
            s.gate(WHITE, [0., 0., 12., 7.], 0., 14.);
            s.gate(WHITE, [9., 0., 6., 7.], 0., 12.);
            s.gate(WHITE, [-9., 0., 6., 7.], 0., 12.);
        }
        "millennium-bridge" => {
            // The Tate Modern forecourt fixes the south bank below the
            // north landing. Descend to the plaza over the final 25 m.
            s.span(METAL, [12.5, 0., 300., 5.], 0., 12.);
            s.roadway(METAL, [5., 1.32], 8, |t| {
                Vec3::new(-162.5 + 25. * t, 9.8 + 2.2 * t, 0.)
            });
            s.block(METAL, [72., 0., 14., 10.], 0., 9.);
            s.block(METAL, [-72., 0., 14., 10.], 0., 9.);
        }
        "monument-to-the-great-fire-of-london" => {
            s.column(PALE, [0., 0., 8., 8.], 0., 62.);
            s.globe(GOLD, [0., 0., 3., 3.], 60., 63.);
        }
        "nelsons-column" => {
            s.column(STONE, [0., 0., 10., 10.], 0., 52.);
            s.oval(DARK, [7., 0., 5., 11.], 0., 3.);
            s.oval(DARK, [-7., 0., 5., 11.], 0., 3.);
        }
        "no-1-court" => {
            s.field(COPPER, [0., 0., 86., 98.], 0., 23.);
            s.block(WHITE, [30., 0., 32., 95.], 23., 27.);
            s.block(WHITE, [-30., 0., 32., 95.], 23., 27.);
        }
        "no-2-court" => {
            s.field(COPPER, [0., 0., 62., 74.], 0., 11.);
            s.block(TILE, [25., 0., 16., 57.], 11., 13.);
            s.block(TILE, [-25., 0., 16., 57.], 11., 13.);
        }
        "no-3-court" => {
            s.field(GLASS, [0., 0., 54., 72.], 0., 9.);
            s.masonry(COPPER, [0., -31., 38., 8.], 0., 13.);
        }
        "o2-academy-brixton" => {
            s.masonry(SAND, [0., 0., 46., 59.], 0., 19.);
            s.gate(PALE, [0., 30., 16., 5.], 0., 21.);
            s.rotunda(COPPER, [0., 28., 10., 10.], 19., 26.);
        }
        "o2-forum-kentish-town" => {
            s.masonry(BRICK, [0., 0., 33., 49.], 0., 18.);
            s.masonry(PALE, [0., 25., 31., 4.], 0., 16.);
            s.block(DARK, [0., 28., 24., 3.], 4., 6.);
        }
        "one-canada-square" => {
            s.curtain(METAL, [0., 0., 53., 53.], 0., 205.);
            s.shard(METAL, [0., 0., 53., 53.], 205., 235.);
        }
        "piccadilly-circus" => {
            s.pool(WATER, [0., 0., 11., 11.], 0., 1.1);
            s.column(DARK, [0., 0., 6., 6.], 0., 8.);
            s.statue(DARK, [0., 0., 2., 2.], 8., 11.);
        }
        "queen-victoria-memorial" => {
            s.oval(WHITE, [0., 0., 28., 28.], 0., 3.);
            s.setback(WHITE, [0., 0., 12., 12.], 3., 19.);
            s.statue(GOLD, [0., 0., 5., 5.], 19., 25.);
            s.statue(DARK, [11., 0., 4., 4.], 3., 8.);
            s.statue(DARK, [-11., 0., 4., 4.], 3., 8.);
        }
        "royal-albert-hall" => {
            s.drum(BRICK, [0., 0., 83., 72.], 0., 27.);
            s.vault(METAL, [0., 0., 81., 71.], 27., 41.);
            s.oval(SAND, [0., 0., 86., 75.], 21., 23.);
            s.gate(PALE, [33., 12., 14., 12.], 0., 20.);
            s.gate(PALE, [-33., 12., 14., 12.], 0., 20.);
        }
        "royal-ballet-and-opera" => {
            s.masonry(SAND, [0., 0., 70., 69.], 0., 32.);
            s.portico(PALE, [0., 38., 39., 11.], 0., 24.);
            s.barrel(GLASS, [43., 2., 21., 64.], 14., 27.);
        }
        "royal-observatory-greenwich" => {
            s.pitched(BRICK, [0., 0., 23., 14.], 14.);
            s.rotunda(COPPER, [15., 0., 11., 11.], 0., 19.);
            s.dial(BRICK, [-10., 4., 4., 4.], 0., 17.);
            s.needle(RED, [-10., 4., 1., 2.], 17., 23.);
        }
        "shakespeares-globe" => {
            s.ring(WHITE, Vec2::new(0., 0.), [11.5, 15.5], 0., 13.);
            s.ring(SAND, Vec2::new(0., 0.), [11., 16.5], 13., 16.);
            s.pitched(WHITE, [0., -9., 17., 9.], 21.);
        }
        "tate-modern" => {
            s.masonry(BRICK, [0., 0., 153., 81.], 0., 33.);
            s.masonry(BRICK, [0., 32., 12., 15.], 0., 99.);
            s.curtain(GLASS, [0., -11., 146., 17.], 33., 40.);
            s.lean(BRICK, [43., -58., 44., 44.], 0., 64.);
        }
        "the-gherkin" => {
            s.gherkin();
        }
        "the-o2" => {
            s.oval(WHITE, [0., 0., 362., 362.], 0., 9.);
            s.vault(WHITE, [0., 0., 365., 365.], 9., 52.);
            s.tent();
        }
        "the-shard" => {
            s.shard(GLASS, [0., 0., 69., 55.], 0., 310.);
            s.shard(METAL, [10., 5., 43., 39.], 0., 287.);
            s.shard(GLASS, [-10., -2., 45., 52.], 0., 295.);
        }
        "theatre-royal-drury-lane" => {
            s.masonry(SAND, [0., 0., 44., 68.], 0., 22.);
            s.portico(WHITE, [0., 37., 35., 9.], 0., 17.);
            s.pitched(PALE, [0., -12., 37., 39.], 30.);
        }
        "tower-of-london" => {
            s.masonry(PALE, [0., 0., 37., 31.], 0., 27.);
            s.belfry(PALE, [16., 14., 6., 6.], 0., 36.);
            s.belfry(PALE, [-16., 14., 6., 6.], 0., 36.);
            s.belfry(PALE, [16., -14., 6., 6.], 0., 36.);
            s.belfry(PALE, [-16., -14., 6., 6.], 0., 36.);
            s.curtainwall();
        }
        "trafalgar-square" => {
            s.block(STONE, [0., 0., 86., 51.], 0., 0.8);
            s.pool(WATER, [21., 0., 24., 24.], 0., 1.4);
            s.pool(WATER, [-21., 0., 24., 24.], 0., 1.4);
            s.oval(PALE, [21., 0., 7., 7.], 0., 4.);
            s.oval(PALE, [-21., 0., 7., 7.], 0., 4.);
            s.statue(DARK, [38., -18., 4., 6.], 0., 9.);
            s.statue(DARK, [-38., -18., 4., 6.], 0., 9.);
        }
        "wellington-arch" => {
            s.gate(SAND, [0., 0., 18., 9.], 0., 22.);
            s.portico(PALE, [0., 5., 15., 3.], 0., 18.);
            s.statue(DARK, [0., 0., 8., 6.], 22., 28.);
        }
        "westminster-abbey" => {
            s.nave(PALE, [0., 0., 63., 141.], 34.);
            s.belfry(PALE, [12., 62., 15., 15.], 0., 69.);
            s.belfry(PALE, [-12., 62., 15., 15.], 0., 69.);
            s.gate(PALE, [0., 68., 13., 9.], 0., 19.);
        }
        "westminster-cathedral" => {
            s.nave(BRICK, [0., 0., 48., 102.], 33.);
            s.rotunda(METAL, [0., 19., 24., 25.], 26., 41.);
            s.rotunda(METAL, [0., -15., 25., 25.], 26., 43.);
            s.dial(BRICK, [21., 46., 10., 10.], 0., 87.);
        }
        "wimbledon-centre-court" => {
            s.field(COPPER, [0., 0., 91., 109.], 0., 21.);
            s.block(WHITE, [36., 0., 27., 98.], 21., 25.);
            s.block(WHITE, [-36., 0., 27., 98.], 21., 25.);
            s.block(WHITE, [0., -43., 66., 24.], 21., 25.);
            s.masonry(COPPER, [0., 51., 40., 17.], 0., 24.);
        }
        "wyndhams-theatre" => {
            s.masonry(WHITE, [0., 0., 29., 38.], 0., 21.);
            s.portico(WHITE, [0., 19., 21., 5.], 0., 20.);
            s.rotunda(METAL, [11., 15., 6., 6.], 21., 26.);
            s.rotunda(METAL, [-11., 15., 6., 6.], 21., 26.);
        }
        _ => return None,
    }
    Some(())
}

// Smirke's quadrangle (1852), the Reading Room and its book stacks in the court
// (1857), Foster's Great Court (2000); hollow up close (see `great_court`).
fn british_museum(s: &mut Site) {
    use super::super::great_court as court;
    s.masonry(SAND, [71., 0., 33., 131.], 0., 24.);
    s.masonry(SAND, [-71., 0., 33., 131.], 0., 24.);
    let south = [0., 58., 176., 31.];
    if s.near() {
        court::south_range(s);
        s.facade(DARK, south, 0., court::SOUTH_TOP_M, false);
    } else {
        s.masonry(PALE, south, 0., 24.);
    }
    s.masonry(PALE, [0., -59., 174., 29.], 0., 23.);
    s.portico(PALE, [0., 79., 72., 15.], 0., 25.);
    let drum = match s.phase {
        Some("quadrangle") => None,
        Some("reading-room") => Some(court::DRUM_TOP_M[0]),
        _ => Some(court::DRUM_TOP_M[1]),
    };
    if let Some(top) = drum {
        if s.near() {
            court::reading_room(s, top);
        } else {
            s.drum(STONE, [0., 0., 44., 44.], 0., top);
            s.vault(
                court::LEAD,
                [0., 0., 44., 44.],
                top,
                top + court::DOME_RISE_M,
            );
        }
    }
    match s.phase {
        Some("quadrangle") => {}
        Some("reading-room") => court::stacks(s),
        _ => {
            court::roof(s);
            if s.near() {
                court::stairs(s);
            }
        }
    }
}
