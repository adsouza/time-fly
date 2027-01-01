use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    build_part_1(s, name)
        .or_else(|| build_part_2(s, name))
        .or_else(|| build_part_3(s, name))
        .or_else(|| grand(s, name).or_else(|| gantry_plaza::build(s, name)))
}

fn build_part_1(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "4-world-trade-center" => {
            s.curtain(GLASS, [0., 0., 60., 55.], 0., 187.);
            s.curtain(GLASS, [-8., 0., 44., 55.], 187., 298.);
        }
        "7-world-trade-center" => {
            s.curtain(GLASS, [0., 0., 74., 37.], 0., 226.);
            s.block(METAL, [0., 0., 74.8, 39.], 0., 28.);
        }
        "9-11-memorial-museum" => {
            s.lean(GLASS, [0., 0., 24., 39.], 0., 18.);
            s.block(METAL, [5., -2., 14., 36.], 0., 15.);
        }
        "apollo-theater" | "apollo-theater-auditorium" => return apollo::build(s, name),
        "apple-fifth-avenue" => {
            s.cube();
        }
        "apple-soho" => {
            s.masonry(BRICK, [0., 0., 23., 42.], 0., 13.);
            s.gate(PALE, [0., 21., 7., 2.], 0., 10.);
            s.curtain(GLASS, [7., 21., 5., 1.], 0., 7.);
            s.curtain(GLASS, [-7., 21., 5., 1.], 0., 7.);
        }
        "barclays-center" => {
            s.arena(BRICK, [0., 0., 154., 182.], 0., 39.);
            s.ring(BRICK, Vec2::new(0., 86.), [19., 36.5], 24., 28.);
        }
        "ellis-island-national-museum-of-immigration" => {
            s.pitched(BRICK, [0., 0., 89., 39.], 24.);
            s.corner_domes([37., 15., 13.], 18., 38.);
            s.gate(PALE, [0., 21., 22., 7.], 0., 23.);
        }
        "flatiron-building" => {
            s.flatiron();
        }
        "george-washington-bridge" => {
            s.suspension(METAL, [0., 0., 1450., 38.], 67., 184.);
            s.block(TILE, [0., 0., 1450., 32.], 55., 59.);
            s.viaduct([725., 1050.], [67., 40.], 38.);
        }
        "lincoln-center" => {
            s.masonry(PALE, [0., 0., 95., 67.], 0., 36.);
            s.masonry(WHITE, [71., 38., 36., 86.], 0., 24.);
            s.masonry(WHITE, [-71., 38., 36., 86.], 0., 24.);
            s.portico(WHITE, [0., 35., 79., 11.], 0., 34.);
            s.pool(WATER, [0., 69., 21., 21.], 0., 1.);
        }
        "little-island" => {
            s.island();
        }
        _ => return None,
    }
    Some(())
}

fn build_part_2(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "madison-square-garden" => {
            s.drum(STONE, [0., 0., 136., 136.], 0., 39.);
            s.vault(METAL, [0., 0., 136., 136.], 39., 46.);
            s.masonry(PALE, [0., 67., 76., 21.], 0., 20.);
        }
        "metlife-building" => {
            s.masonry(PALE, [0., 0., 96., 46.], 0., 41.);
            s.curtain(METAL, [0., 0., 91., 37.], 41., 246.);
            s.curtain(METAL, [0., 0., 67., 46.], 41., 240.);
        }
        "new-york-city-hall" => {
            s.masonry(WHITE, [0., 0., 78., 19.], 0., 19.);
            s.masonry(WHITE, [31., 6., 16., 32.], 0., 22.);
            s.masonry(WHITE, [-31., 6., 16., 32.], 0., 22.);
            s.portico(WHITE, [0., 12., 24., 7.], 0., 19.);
            s.dial(PALE, [0., 0., 9., 9.], 19., 36.);
        }
        "new-york-public-library" => {
            s.masonry(PALE, [0., 0., 109., 75.], 0., 23.);
            s.portico(WHITE, [0., 40., 43., 11.], 0., 27.);
            s.statue(PALE, [18., 50., 4., 3.], 0., 5.);
            s.statue(PALE, [-18., 50., 4., 3.], 0., 5.);
        }
        "new-york-state-pavilion" => {
            s.ring(GOLD, Vec2::new(0., 0.), [37.5, 43.5], 28., 31.);
            s.needle(PALE, [37., 0., 7., 17.], 0., 37.);
            s.needle(PALE, [-37., 0., 7., 17.], 0., 37.);
            s.needle(PALE, [51., 27., 9., 23.], 0., 69.);
            s.needle(PALE, [51., 6., 8., 20.], 0., 55.);
        }
        "radio-city-music-hall" => {
            s.masonry(SAND, [0., 0., 63., 66.], 0., 28.);
            s.block(RED, [27., 34., 3., 3.], 5., 37.);
            s.block(RED, [-27., 34., 3., 3.], 5., 37.);
            s.block(METAL, [0., 35., 62., 6.], 7., 9.);
        }
        "rockefeller-center" => {
            s.masonry(PALE, [0., 0., 118., 66.], 0., 37.);
            s.masonry(SAND, [0., 0., 91., 43.], 37., 192.);
            s.masonry(PALE, [0., 0., 78., 33.], 192., 260.);
            s.pool(WATER, [0., 56., 44., 27.], 0., 1.);
        }
        "sports-illustrated-stadium" => {
            s.field(TILE, [0., 0., 151., 186.], 0., 27.);
            s.ring(METAL, Vec2::new(0., 0.), [59., 82.5], 27., 34.);
        }
        "stonewall-inn" => {
            s.masonry(BRICK, [0., 0., 16., 15.], 0., 8.);
            s.block(DARK, [0., 8., 16., 1.], 3., 4.);
            s.curtain(GLASS, [4., 8., 5., 1.], 0., 3.);
            s.curtain(GLASS, [-4., 8., 5., 1.], 0., 3.);
            s.rainbow();
        }
        "st-patricks-cathedral" => {
            s.nave(STONE, [0., 0., 53., 101.], 43.);
            s.belfry(PALE, [16., 42., 12., 12.], 0., 101.);
            s.belfry(PALE, [-16., 42., 12., 12.], 0., 101.);
            s.gate(PALE, [0., 49., 16., 7.], 0., 24.);
        }
        "times-square" => {
            s.masonry(DARK, [0., 0., 15., 42.], 0., 94.);
            s.block(BLUE, [8., 1., 2., 32.], 12., 69.);
            s.block(BLUE, [-8., 1., 2., 32.], 12., 69.);
            s.block(RED, [0., 22., 14., 2.], 35., 83.);
            s.block(GOLD, [0., 22., 14., 2.], 12., 33.);
            s.block(METAL, [0., 0., 0.6, 0.6], 94., 98.);
            s.globe(WHITE, [0., 0., 4., 4.], 97., 101.);
        }
        "united-nations" => {
            s.curtain(GLASS, [0., 0., 87., 23.], 0., 155.);
            s.masonry(WHITE, [0., 39., 99., 45.], 0., 18.);
            s.sail(WHITE, [16., 38., 66., 43.], 16., 31.);
        }
        _ => return None,
    }
    Some(())
}

fn build_part_3(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "verrazzanonarrows-bridge" => {
            s.suspension(METAL, [0., 0., 2039., 32.], 73., 211.);
            s.block(TILE, [0., 0., 2039., 29.], 61., 65.);
            for side in [-1., 1.] {
                s.viaduct(
                    [side * 1019.5, side * 1615.],
                    [73., if side < 0. { 32. } else { 19. }],
                    32.,
                );
            }
        }
        "washington-square-arch" => {
            s.gate(WHITE, [0., 0., 18., 6.], 0., 22.);
            s.statue(WHITE, [6., 3., 2., 2.], 0., 7.);
            s.statue(WHITE, [-6., 3., 2., 2.], 0., 7.);
        }
        "whitney-museum-of-american-art" => {
            s.masonry(METAL, [0., 0., 52., 60.], 0., 19.);
            s.masonry(WHITE, [-5., -5., 43., 47.], 19., 38.);
            s.masonry(METAL, [-9., -11., 35., 35.], 38., 53.);
            s.curtain(GLASS, [0., 31., 54., 9.], 0., 11.);
        }
        "world-trade-center-oculus" => {
            s.oval(WHITE, [0., 0., 104., 38.], 0., 11.);
            s.oval(GLASS, [0., 0., 98., 32.], 11., 14.);
            s.oculus();
        }
        _ => return None,
    }
    Some(())
}

/// The great museums, each a model of several entries, and the old churches.
fn grand(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "american-museum-of-natural-history"
        | "roosevelt-memorial"
        | "hayden-planetarium"
        | "gilder-center" => super::natural_history::build(s, name),
        "museum-of-modern-art" | "moma-sculpture-garden" | "moma-towers" => {
            super::moma::build(s, name);
        }
        "trinity-church"
        | "st-pauls-chapel"
        | "old-st-patricks-cathedral"
        | "riverside-church"
        | "riverside-church-parish-house"
        | "cathedral-of-st-john-the-divine" => return super::new_york_churches::build(s, name),
        "metropolitan-museum-of-art"
        | "temple-of-dendur"
        | "met-arms-and-armor"
        | "astor-court"
        | "met-roof-garden" => super::metropolitan::build(s, name),
        _ => return None,
    }
    Some(())
}
