use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "american-veterans-disabled-for-life-memorial" => {
            s.pool(WATER, [0., 0., 41., 27.], 0., 1.1);
            s.block(METAL, [0., -13., 33., 1.], 0., 3.);
            s.shard(DARK, [0., 0., 8., 8.], 0., 3.);
        }
        "apple-carnegie-library" => {
            s.masonry(PALE, [0., 0., 52., 35.], 0., 16.);
            s.portico(WHITE, [0., 19., 24., 8.], 0., 18.);
            s.gate(SAND, [19., 17., 9., 5.], 0., 13.);
            s.gate(SAND, [-19., 17., 9., 5.], 0., 13.);
        }
        "audi-field" => {
            s.field(DARK, [0., 0., 145., 181.], 0., 23.);
            s.block(RED, [58., 0., 33., 166.], 21., 30.);
            s.block(TILE, [-61., 0., 18., 143.], 22., 24.);
        }
        "capital-one-arena" => {
            s.masonry(BRICK, [0., 0., 140., 159.], 0., 31.);
            s.barrel(METAL, [0., 0., 124., 147.], 30., 39.);
            s.drum(GLASS, [54., 63., 42., 38.], 0., 32.);
        }
        "district-of-columbia-war-memorial" => {
            s.memorial();
        }
        "founders-library" => {
            s.pitched(BRICK, [0., 0., 69., 24.], 18.);
            s.dial(WHITE, [0., 4., 9., 9.], 0., 38.);
            s.portico(WHITE, [0., 14., 19., 6.], 0., 15.);
        }
        "frederick-douglass-national-historic-site" => {
            s.pitched(WHITE, [0., 0., 19., 13.], 12.);
            s.pitched(WHITE, [2., -9., 11., 15.], 10.);
            s.portico(PALE, [0., 7., 18., 4.], 0., 7.);
        }
        "kennedy-center" => {
            s.curtain(DARK, [0., 0., 191., 90.], 0., 25.);
            s.portico(WHITE, [0., 47., 182., 11.], 0., 25.);
            s.block(WHITE, [0., 0., 199., 105.], 25., 29.);
        }
        "korean-war-veterans-memorial" => {
            s.lawn(GRASS, [0., 0., 35., 34.], 0., 1.);
            s.veterans();
        }
        "library-of-congress" => {
            s.masonry(SAND, [54., 0., 31., 121.], 0., 25.);
            s.masonry(SAND, [-54., 0., 31., 121.], 0., 25.);
            s.masonry(PALE, [0., 40., 125., 37.], 0., 28.);
            s.rotunda(COPPER, [0., 21., 39., 39.], 26., 53.);
            s.portico(WHITE, [0., 60., 39., 10.], 0., 27.);
        }
        "martin-luther-king-jr-memorial" => {
            s.lean(PALE, [-7., 0., 8., 6.], 0., 10.);
            s.lean(PALE, [7., 0., 6., 7.], 0., 10.);
            s.statue(WHITE, [0., 7., 6., 5.], 0., 10.);
        }
        "national-air-and-space-museum" => {
            s.masonry(PALE, [68., 0., 48., 79.], 0., 23.);
            s.masonry(PALE, [-68., 0., 48., 79.], 0., 23.);
            s.curtain(GLASS, [0., 0., 94., 66.], 0., 21.);
            s.masonry(PALE, [0., 0., 52., 77.], 0., 23.);
        }
        _ => return None,
    }
    Some(())
}
