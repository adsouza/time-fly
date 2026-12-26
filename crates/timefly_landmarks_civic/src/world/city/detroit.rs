use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "ambassador-bridge" => {
            s.suspension(BLUE, [0., 0., 1120., 19.], 47., 118.);
            for side in [-1., 1.] {
                s.viaduct([side * 560., side * 1040.], [47., 9.], 19.);
            }
        }
        "american-coney-island" => {
            s.masonry(PALE, [0., 0., 22., 15.], 0., 6.);
            s.block(RED, [0., 9., 25., 4.], 3., 5.);
            s.block(GOLD, [0., 8., 12., 2.], 6., 8.);
        }
        "apple-downtown-detroit" => {
            s.masonry(SAND, [0., 0., 23., 33.], 0., 18.);
            s.curtain(GLASS, [0., 17., 21., 3.], 0., 9.);
            s.block(METAL, [0., 17., 24., 4.], 9., 10.);
        }
        "basilica-of-ste-anne-de-detroit" => {
            s.nave(BRICK, [0., 0., 32., 63.], 24.);
            s.belfry(BRICK, [10., 27., 8., 8.], 0., 56.);
            s.belfry(BRICK, [-10., 27., 8., 8.], 0., 56.);
            s.gate(PALE, [0., 31., 11., 4.], 0., 16.);
        }
        "belle-isle-aquarium" => {
            s.barrel(COPPER, [0., 0., 19., 53.], 5., 11.);
            s.masonry(RED, [0., 0., 21., 53.], 0., 6.);
            s.gate(SAND, [0., 27., 9., 5.], 0., 11.);
        }
        "detroit-institute-of-arts" => {
            s.masonry(WHITE, [0., 0., 132., 68.], 0., 24.);
            s.portico(PALE, [0., 37., 46., 13.], 0., 27.);
            s.masonry(SAND, [45., 21., 41., 36.], 0., 27.);
            s.masonry(SAND, [-45., 21., 41., 36.], 0., 27.);
            s.statue(DARK, [0., 51., 4., 4.], 0., 5.);
        }
        "ford-piquette-avenue-plant" => {
            s.masonry(BRICK, [0., 0., 123., 19.], 0., 14.);
            s.block(SAND, [0., 0., 124., 21.], 14., 15.);
            s.masonry(BRICK, [48., 0., 12., 15.], 0., 19.);
        }
        "greektown-historic-district" => {
            s.pitched(BRICK, [0., 14., 78., 19.], 14.);
            s.masonry(RED, [0., -14., 72., 18.], 0., 18.);
            s.block(BLUE, [0., 4., 71., 2.], 4., 6.);
            s.dial(SAND, [23., -8., 8., 8.], 0., 27.);
        }
        "little-caesars-arena" => {
            s.arena(TILE, [0., 0., 158., 177.], 0., 38.);
            s.masonry(BRICK, [0., 72., 124., 36.], 0., 21.);
            s.drum(GLASS, [59., 56., 31., 31.], 0., 25.);
            s.drum(GLASS, [-59., 56., 31., 31.], 0., 25.);
        }
        "henry-ford-museum-of-american-innovation" => {
            s.masonry(BRICK, [0., 0., 185., 71.], 0., 18.);
            s.pitched(BRICK, [0., 37., 61., 23.], 24.);
            s.dial(WHITE, [0., 43., 9., 9.], 0., 42.);
            s.portico(WHITE, [59., 36., 42., 9.], 0., 17.);
            s.portico(WHITE, [-59., 36., 42., 9.], 0., 17.);
        }
        "michigan-central" => {
            s.masonry(PALE, [0., 0., 116., 63.], 0., 26.);
            s.masonry(SAND, [0., -9., 92., 27.], 26., 70.);
            s.barrel(METAL, [0., 6., 41., 51.], 23., 34.);
            s.gate(WHITE, [0., 32., 41., 8.], 0., 23.);
        }
        "motown-museum" => {
            s.pitched(WHITE, [0., 0., 11., 19.], 8.);
            s.masonry(BLUE, [0., 8., 12., 6.], 0., 6.);
            s.block(WHITE, [0., 11., 13., 2.], 4., 5.);
            s.pitched(BRICK, [15., 0., 11., 19.], 9.);
        }
        _ => return None,
    }
    Some(())
}
