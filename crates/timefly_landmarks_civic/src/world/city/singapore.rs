use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "anderson-bridge" => {
            s.arcades(METAL, [0., 0., 70., 26.], 0., 5., 3);
            s.anderson();
        }
        "apple-marina-bay-sands" => {
            s.oval(TILE, [0., 0., 32., 32.], 0., 3.);
            s.vault(GLASS, [0., 0., 32., 32.], 3., 18.);
            s.ring(METAL, Vec2::new(0., 0.), [15., 16.], 3., 4.);
        }
        "artscience-museum" => {
            s.drum(METAL, [0., 0., 31., 31.], 0., 16.);
            s.lotus();
        }
        "buddha-tooth-relic-temple" => {
            s.masonry(RED, [0., 0., 51., 41.], 0., 18.);
            s.pavilion([0., 0., 55., 45.], 18., 4.94, TILE);
            s.pavilion([0., 0., 33., 29.], 26., 4.94, TILE);
            s.pavilion([0., 0., 19., 16.], 34., 3.7, TILE);
        }
        "chijmes" => {
            s.nave(WHITE, [0., 0., 25., 46.], 21.);
            s.belfry(PALE, [0., 21., 7., 7.], 0., 38.);
            s.pitched(WHITE, [5., -35., 62., 14.], 14.);
        }
        "civilian-war-memorial" => {
            s.shard(PALE, [3., 3., 4., 4.], 0., 68.);
            s.shard(PALE, [-3., 3., 4., 4.], 0., 68.);
            s.shard(PALE, [3., -3., 4., 4.], 0., 68.);
            s.shard(PALE, [-3., -3., 4., 4.], 0., 68.);
            s.stairs([0., 0., 24., 24.], 0., 3.);
        }
        "esplanade-bridge" => {
            s.arcades(STONE, [0., 0., 284., 28.], 0., 11., 7);
            s.block(WHITE, [0., 13., 284., 1.], 11., 12.);
            s.block(WHITE, [0., -13., 284., 1.], 11., 12.);
        }
        "helix-bridge" => {
            s.span(TILE, [0., 0., 280., 6.], 0., 7.);
            s.helix();
        }
        "lau-pa-sat" => {
            s.oval(PALE, [0., 0., 82., 82.], 0., 5.);
            s.shard(COPPER, [0., 0., 85., 85.], 0., 15.);
            s.dial(WHITE, [0., 0., 6., 6.], 13., 21.);
        }
        "merlion" => {
            s.oval(WHITE, [0., 0., 6., 6.], 0., 1.);
            s.merlion();
        }
        "national-gallery-singapore" => {
            s.masonry(SAND, [0., 0., 127., 59.], 0., 26.);
            s.portico(WHITE, [0., 31., 91., 11.], 0., 27.);
            s.rotunda(COPPER, [45., -4., 26., 26.], 25., 49.);
            s.block(GOLD, [0., 0., 132., 61.], 26., 29.);
        }
        "raffles-hotel" => {
            s.pitched(WHITE, [39., 0., 19., 84.], 16.);
            s.pitched(WHITE, [-39., 0., 19., 84.], 16.);
            s.pitched(PALE, [0., 34., 94., 25.], 19.);
            s.portico(WHITE, [0., 47., 31., 7.], 0., 16.);
            s.lawn(GRASS, [0., -8., 47., 54.], 0., 1.);
        }
        "raffles-statue" => {
            s.statue(DARK, [0., 0., 3., 3.], 0., 7.);
        }
        "singapore-flyer" => {
            s.wheel(WHITE, [0., 0., 150., 56.], 0., 165.);
            s.masonry(METAL, [0., 0., 88., 52.], 0., 15.);
            s.truss(WHITE, [37., 14., 8., 8.], 0., 32.);
            s.truss(WHITE, [-37., 14., 8., 8.], 0., 32.);
        }
        "sri-veeramakaliamman-temple" => {
            s.masonry(SAND, [0., 0., 21., 37.], 0., 11.);
            s.setback(BLUE, [0., 17., 12., 7.], 0., 23.);
            s.statue(ROSE, [8., 16., 2., 2.], 11., 15.);
            s.statue(ROSE, [-8., 16., 2., 2.], 11., 15.);
            s.shard(GOLD, [0., 17., 6., 4.], 23., 27.);
        }
        "st-andrews-cathedral" => {
            s.nave(WHITE, [0., 0., 38., 68.], 24.);
            s.belfry(WHITE, [0., 31., 9., 9.], 0., 63.);
            s.belfry(WHITE, [11., 29., 5., 5.], 0., 31.);
            s.belfry(WHITE, [-11., 29., 5., 5.], 0., 31.);
        }
        "sultan-mosque" => {
            s.masonry(PALE, [0., 0., 42., 47.], 0., 17.);
            s.rotunda(GOLD, [0., 9., 19., 19.], 17., 34.);
            s.needle(WHITE, [18., 20., 5., 6.], 0., 30.);
            s.needle(WHITE, [-18., 20., 5., 6.], 0., 30.);
            s.needle(SAND, [18., -20., 5., 6.], 0., 29.);
            s.needle(SAND, [-18., -20., 5., 6.], 0., 29.);
            s.gate(SAND, [0., 24., 13., 5.], 0., 15.);
        }
        "supreme-court-of-singapore" => {
            s.masonry(METAL, [0., 0., 74., 58.], 0., 33.);
            s.curtain(GLASS, [0., -2., 67., 36.], 33., 42.);
            s.drum(METAL, [0., 0., 64., 64.], 42., 49.);
        }
        "ten-square" => {
            s.curtain(DARK, [0., 0., 19., 17.], 0., 39.);
            s.block(RED, [0., 0., 21., 18.], 39., 41.);
            s.block(BLUE, [0., 9., 17., 1.], 7., 33.);
        }
        "the-fullerton-hotel" => {
            s.masonry(SAND, [0., 0., 114., 49.], 0., 37.);
            s.portico(PALE, [0., 25., 89., 9.], 0., 31.);
            s.masonry(PALE, [42., 3., 25., 41.], 0., 42.);
            s.masonry(PALE, [-42., 3., 25., 41.], 0., 42.);
        }
        "the-fullerton-waterboat-house" => {
            s.masonry(WHITE, [0., 0., 32., 16.], 0., 12.);
            s.drum(WHITE, [-13., 0., 15., 15.], 0., 13.);
            s.block(METAL, [0., 0., 36., 17.], 12., 14.);
        }
        "victoria-theatre-and-concert-hall" => {
            s.pitched(WHITE, [17., 0., 24., 49.], 22.);
            s.pitched(WHITE, [-17., 0., 24., 49.], 22.);
            s.dial(PALE, [0., 11., 9., 9.], 0., 54.);
            s.portico(WHITE, [17., 25., 18., 6.], 0., 17.);
            s.portico(WHITE, [-17., 25., 18., 6.], 0., 17.);
        }
        _ => return None,
    }
    Some(())
}
