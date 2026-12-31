use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "bourbon-street" => {
            s.pitched(BRICK, [0., 13., 97., 14.], 13.);
            s.pitched(ROSE, [0., -13., 91., 13.], 11.);
            s.block(TILE, [0., 5., 92., 4.], 7., 8.);
            s.block(COPPER, [0., -5., 88., 4.], 5., 6.);
        }
        "cafe-du-monde" => {
            s.pitched(PALE, [0., 0., 23., 13.], 8.);
            s.block(COPPER, [0., 11., 32., 12.], 4., 5.);
            s.block(WHITE, [14., 15., 1., 1.], 0., 4.);
            s.block(WHITE, [-14., 15., 1., 1.], 0., 4.);
        }
        "galatoires" => {
            s.masonry(PALE, [0., 0., 13., 23.], 0., 12.);
            s.masonry(WHITE, [0., 12., 14., 4.], 0., 7.);
            s.block(COPPER, [0., 14., 15., 4.], 4., 5.);
        }
        "labranche-house" => {
            s.pitched(ROSE, [0., 0., 28., 15.], 15.);
            s.block(TILE, [0., 8., 31., 4.], 5., 6.);
            s.block(TILE, [0., 8., 31., 4.], 9., 10.);
            s.block(TILE, [14., 9., 1., 1.], 0., 12.);
            s.block(TILE, [-14., 9., 1., 1.], 0., 12.);
        }
        "lafittes-blacksmith-shop" => {
            s.pitched(SAND, [0., 0., 19., 11.], 8.);
            s.block(BRICK, [5., 0., 2., 2.], 0., 10.);
            s.block(BRICK, [-5., 0., 2., 2.], 0., 10.);
            s.block(COPPER, [0., 6., 16., 2.], 3., 4.);
        }
        "musical-legends-park" => {
            s.lawn(GRASS, [0., 0., 19., 33.], 0., 1.);
            s.statue(GOLD, [4., 6., 2., 2.], 1., 3.);
            s.statue(GOLD, [-4., 6., 2., 2.], 1., 3.);
            s.statue(DARK, [0., -4., 2., 2.], 1., 3.);
            s.pitched(SAND, [0., -14., 17., 7.], 7.);
        }
        "old-absinthe-house" => {
            s.pitched(ROSE, [0., 0., 19., 15.], 11.);
            s.block(DARK, [0., 8., 21., 5.], 5., 6.);
            s.gate(PALE, [6., 7., 4., 3.], 0., 5.);
            s.gate(PALE, [-6., 7., 4., 3.], 0., 5.);
        }
        "preservation-hall" => {
            s.masonry(SAND, [0., 0., 10., 21.], 0., 9.);
            s.block(TILE, [0., 11., 11., 3.], 4., 5.);
            s.block(COPPER, [3., 11., 2., 1.], 0., 4.);
            s.block(COPPER, [-3., 11., 2., 1.], 0., 4.);
        }
        "royal-sonesta" => {
            s.masonry(BRICK, [0., 0., 64., 40.], 0., 23.);
            s.masonry(PALE, [22., 11., 18., 15.], 0., 25.);
            s.masonry(PALE, [-22., 11., 18., 15.], 0., 25.);
            s.block(TILE, [0., 20., 65., 5.], 6., 7.);
            s.block(TILE, [0., 20., 65., 5.], 11., 12.);
        }
        "st-louis-cathedral" => {
            s.nave(WHITE, [0., 0., 31., 54.], 26.);
            s.belfry(WHITE, [11., 23., 7., 7.], 0., 41.);
            s.belfry(WHITE, [-11., 23., 7., 7.], 0., 41.);
            s.belfry(WHITE, [0., 24., 9., 9.], 0., 56.);
            s.gate(PALE, [0., 27., 18., 7.], 0., 15.);
        }
        "steamboat-natchez" => wharf(s),
        _ => return None,
    }
    Some(())
}

/// The Toulouse Street wharf, where the Natchez lies between her cruises
/// (`timefly_ships::steamboat` draws her): a deck on piles along the levee, the ticket booth, and
/// the gate to the boat. The river is at `y` 0, on the side of `+z`.
fn wharf(s: &mut Site) {
    const DECK: f32 = 2.6;
    s.block(SAND, [0., 0., 98., 19.], DECK - 0.5, DECK);
    s.block(TILE, [0., 9.6, 98., 0.5], DECK - 0.9, DECK + 0.15);
    for k in 0..15 {
        let x = -45.5 + 6.5 * k as f32;
        s.block(TILE, [x, 8.6, 0.5, 0.5], -6., DECK - 0.5);
        s.block(TILE, [x, 3.0, 0.5, 0.5], -6., DECK - 0.5);
    }
    // Bollards for her lines.
    for x in [-40., -24., 24., 40.] {
        s.drum(TILE, [x, 8.4, 0.7, 0.7], DECK, DECK + 0.8);
    }
    // The ticket booth, and the arch the passengers go under.
    s.masonry(WHITE, [-22., -5.5, 12., 5.], DECK, DECK + 3.4);
    s.block(RED, [-22., -5.0, 13.4, 7.], DECK + 3.4, DECK + 3.8);
    for x in [-3.2, 3.2] {
        s.block(WHITE, [x, 4.5, 0.5, 0.5], DECK, DECK + 4.4);
    }
    s.block(RED, [0., 4.5, 8.4, 0.7], DECK + 4.4, DECK + 5.6);
    // A rail along the wharf, open where she is boarded.
    for x in [-27., 27.] {
        s.block(WHITE, [x, 7.4, 42., 0.08], DECK + 1.0, DECK + 1.1);
        for k in 0..8 {
            s.block(
                WHITE,
                [x - 21. + 6. * k as f32, 7.4, 0.1, 0.1],
                DECK,
                DECK + 1.1,
            );
        }
    }
    // Benches under the levee's lamps.
    for x in [10., 22., 34., 44.] {
        s.block(COPPER, [x, -6., 2.4, 0.7], DECK + 0.4, DECK + 0.5);
        s.block(TILE, [x + 3., -6., 0.16, 0.16], DECK, DECK + 4.2);
        s.block(PALE, [x + 3., -6., 0.5, 0.5], DECK + 4.2, DECK + 4.8);
    }
}
