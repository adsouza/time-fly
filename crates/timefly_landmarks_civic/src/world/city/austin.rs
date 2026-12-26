use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "ann-w-richards-congress-avenue-bridge" => {
            s.arcades(SAND, [0., 0., 290., 26.], 0., 15., 6);
            s.block(STONE, [101., 0., 8., 31.], 0., 18.);
            s.block(STONE, [-101., 0., 8., 31.], 0., 18.);
        }
        "apple-domain-northside" => {
            s.curtain(GLASS, [0., 0., 31., 34.], 0., 8.);
            s.block(METAL, [0., 0., 35., 39.], 8., 9.);
            s.block(PALE, [16., 0., 2., 35.], 0., 8.5);
            s.block(PALE, [-16., 0., 2., 35.], 0., 8.5);
        }
        "apple-inc-austin-campus" => {
            s.curtain(GLASS, [47., 0., 54., 82.], 0., 21.);
            s.curtain(GLASS, [-47., 0., 54., 82.], 0., 21.);
            s.masonry(SAND, [0., -41., 139., 22.], 0., 15.);
            s.lawn(GRASS, [0., 0., 37., 67.], 0., 1.);
        }
        "apple-inc-parmer-lane-campus" => {
            s.curtain(METAL, [84., 0., 127., 42.], 0., 24.);
            s.curtain(METAL, [-84., 0., 127., 42.], 0., 24.);
            s.curtain(GLASS, [86., 71., 112., 38.], 0., 23.);
            s.curtain(GLASS, [-86., 71., 112., 38.], 0., 23.);
            s.lawn(GRASS, [0., 33., 57., 111.], 0., 1.);
            s.block(WHITE, [84., 0., 135., 48.], 24., 25.);
            s.block(WHITE, [-84., 0., 135., 48.], 24., 25.);
        }
        "blanton-museum-of-art" => {
            s.pitched(SAND, [0., 0., 83., 43.], 18.);
            s.portico(PALE, [0., 22., 71., 9.], 0., 15.);
            s.sail(WHITE, [21., 46., 26., 25.], 0., 16.);
            s.sail(WHITE, [-21., 46., 26., 25.], 0., 16.);
            s.masonry(WHITE, [-58., 0., 13., 15.], 0., 13.);
        }
        "cota-observation-tower" => {
            s.truss(WHITE, [0., 0., 14., 14.], 0., 77.);
            s.needle(RED, [0., 0., 6., 19.], 0., 78.);
            s.sail(RED, [0., 8., 38., 27.], 0., 34.);
        }
        "cotaland" => {
            s.wheel(RED, [0., 0., 44., 19.], 0., 47.);
            s.needle(BLUE, [38., 0., 5., 13.], 0., 54.);
            s.truss(RED, [41., -37., 12., 12.], 0., 37.);
            s.truss(RED, [-41., -37., 12., 12.], 0., 37.);
            s.barrel(RED, [0., -39., 24., 6.], 2., 35.);
        }
        "formula-1-pit-building" => {
            s.masonry(TILE, [0., 0., 232., 29.], 0., 13.);
            s.curtain(GLASS, [8., 0., 201., 21.], 13., 19.);
            s.block(RED, [0., 0., 246., 35.], 19., 21.);
        }
        "franklin-barbecue" => {
            s.pitched(WHITE, [0., 0., 25., 19.], 7.);
            s.block(COPPER, [0., 11., 27., 5.], 3., 4.);
            s.block(RED, [-8., 12., 9., 1.], 4., 7.);
        }
        "lbj-presidential-library" => {
            s.block(SAND, [0., 0., 44., 41.], 0., 16.);
            s.block(WHITE, [0., 0., 66., 63.], 16., 37.);
            s.curtain(GLASS, [0., 0., 65., 62.], 37., 41.);
            s.stairs([0., 32., 58., 27.], 0., 7.);
        }
        "moody-center" => {
            s.arena(BRICK, [0., 0., 147., 166.], 0., 32.);
            s.drum(GLASS, [0., 59., 113., 54.], 0., 22.);
            s.oval(SAND, [0., 0., 153., 168.], 24., 27.);
        }
        "paramount-theatre" => {
            s.masonry(BRICK, [0., 0., 22., 48.], 0., 21.);
            s.masonry(PALE, [0., 24., 22.6, 5.], 0., 19.);
            s.block(RED, [0., 27., 3., 2.], 5., 22.);
            s.block(GOLD, [0., 27., 21., 6.], 5., 7.);
        }
        "q2-stadium" => {
            s.field(COPPER, [0., 0., 157., 193.], 0., 27.);
            s.block(TILE, [63., 0., 38., 169.], 27., 34.);
            s.block(TILE, [-63., 0., 38., 169.], 27., 34.);
            s.block(TILE, [0., -81., 131., 28.], 27., 33.);
            s.block(TILE, [0., 81., 131., 28.], 27., 33.);
        }
        "sixth-street" => {
            s.masonry(BRICK, [0., 15., 127., 16.], 0., 10.);
            s.pitched(SAND, [0., -16., 119., 17.], 13.);
            s.dial(BRICK, [31., 11., 9., 9.], 0., 23.);
            s.block(RED, [23., 6., 19., 4.], 4., 5.);
            s.block(RED, [-23., 6., 19., 4.], 4., 5.);
        }
        "terry-blacks-barbecue" => {
            s.pitched(BRICK, [0., 0., 39., 21.], 9.);
            s.barrel(METAL, [23., 0., 12., 22.], 4., 7.);
            s.block(DARK, [0., 12., 31., 5.], 4., 5.);
        }
        "texas-state-capitol" => {
            s.masonry(ROSE, [0., 0., 171., 45.], 0., 29.);
            s.masonry(ROSE, [0., 0., 46., 90.], 0., 31.);
            s.rotunda(ROSE, [0., 0., 29., 29.], 29., 81.);
            s.needle(GOLD, [0., 0., 3., 4.], 81., 94.);
            s.portico(ROSE, [0., 46., 39., 12.], 0., 28.);
        }
        "the-driskill" => {
            s.masonry(BRICK, [0., 0., 49., 31.], 0., 19.);
            s.masonry(PALE, [0., -23., 39., 24.], 0., 49.);
            s.gate(SAND, [13., 16., 11., 5.], 0., 16.);
            s.gate(SAND, [-13., 16., 11., 5.], 0., 16.);
            s.rotunda(TILE, [18., 12., 8., 8.], 18., 25.);
        }
        "the-oasis-on-lake-travis" => {
            s.pitched(SAND, [0., 0., 63., 33.], 15.);
            s.masonry(BRICK, [34., 9., 23., 28.], 0., 11.);
            s.masonry(BRICK, [-34., 9., 23., 28.], 0., 11.);
            s.block(BRICK, [0., 28., 81., 14.], 0., 6.);
            s.block(SAND, [0., 42., 88., 15.], 0., 3.);
        }
        "the-original-blacks-bbq" => {
            s.pitched(BRICK, [0., 0., 23., 16.], 8.);
            s.block(DARK, [0., 10., 23., 4.], 3., 4.);
            s.block(GOLD, [0., 8., 11., 2.], 4., 6.);
        }
        _ => return None,
    }
    Some(())
}
