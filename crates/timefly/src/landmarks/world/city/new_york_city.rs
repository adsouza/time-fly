use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "4-world-trade-center" => {
            s.curtain(GLASS, [0., 0., 60., 55.], 0., 187.);
            s.curtain(GLASS, [-8., 0., 44., 55.], 187., 298.);
        }
        "7-world-trade-center" => {
            s.curtain(GLASS, [0., 0., 74., 37.], 0., 226.);
            s.block(METAL, [0., 0., 74., 39.], 0., 28.);
        }
        "9-11-memorial-museum" => {
            s.lean(GLASS, [0., 0., 24., 39.], 0., 18.);
            s.block(METAL, [5., -2., 14., 36.], 0., 15.);
        }
        "american-museum-of-natural-history" => {
            s.masonry(SAND, [0., 0., 138., 64.], 0., 29.);
            s.gate(STONE, [0., 37., 31., 20.], 0., 38.);
            s.belfry(SAND, [61., 23., 13., 13.], 0., 49.);
            s.belfry(SAND, [-61., 23., 13., 13.], 0., 49.);
        }
        "apollo-theater" => {
            s.masonry(PALE, [0., 0., 23., 48.], 0., 15.);
            s.block(RED, [0., 25., 25., 6.], 5., 7.);
            s.block(RED, [-8., 25., 3., 2.], 6., 21.);
        }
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
            s.rotunda(COPPER, [37., 15., 13., 13.], 18., 38.);
            s.rotunda(COPPER, [-37., 15., 13., 13.], 18., 38.);
            s.rotunda(COPPER, [37., -15., 13., 13.], 18., 38.);
            s.rotunda(COPPER, [-37., -15., 13., 13.], 18., 38.);
            s.gate(PALE, [0., 21., 22., 7.], 0., 23.);
        }
        _ => return None,
    }
    Some(())
}
