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
        "national-archives-museum" => {
            s.masonry(PALE, [0., 0., 97., 65.], 0., 30.);
            s.portico(PALE, [0., 35., 74., 12.], 0., 33.);
            s.stairs([40., 42., 12., 15.], 0., 5.);
            s.stairs([-40., 42., 12., 15.], 0., 5.);
        }
        "national-gallery-of-art-west-building" => {
            s.masonry(SAND, [0., 0., 208., 85.], 0., 23.);
            s.rotunda(METAL, [0., 0., 43., 43.], 23., 39.);
            s.portico(PALE, [0., 46., 48., 18.], 0., 25.);
        }
        "national-gallery-of-art-east-building" => {
            s.masonry(PALE, [-33., 2., 43., 67.], 0., 28.);
            s.lean(SAND, [27., 10., 51., 36.], 0., 27.);
            s.shard(GLASS, [8., -16., 49., 48.], 0., 31.);
        }
        "national-museum-of-african-american-history-and-culture" => {
            s.corona();
        }
        "national-museum-of-american-history" => {
            s.masonry(PALE, [0., 0., 191., 91.], 0., 22.);
            s.block(WHITE, [0., 0., 193., 94.], 22., 26.);
            s.curtain(GLASS, [0., 44., 94., 10.], 0., 16.);
        }
        "national-museum-of-natural-history" => {
            s.masonry(SAND, [0., 0., 211., 92.], 0., 27.);
            s.rotunda(COPPER, [0., 17., 49., 49.], 26., 56.);
            s.portico(PALE, [0., 47., 44., 13.], 0., 32.);
        }
        "national-museum-of-the-american-indian" => {
            s.drum(SAND, [0., 0., 90., 72.], 0., 27.);
            s.drum(SAND, [24., 14., 54., 65.], 0., 31.);
            s.drum(SAND, [-28., -17., 55., 46.], 0., 24.);
        }
        "national-portrait-gallery" => {
            s.masonry(PALE, [55., 0., 31., 113.], 0., 21.);
            s.masonry(PALE, [-55., 0., 31., 113.], 0., 21.);
            s.portico(PALE, [55., 58., 26., 9.], 0., 23.);
            s.portico(PALE, [-55., 58., 26., 9.], 0., 23.);
            s.masonry(PALE, [0., -45., 137., 24.], 0., 23.);
            s.masonry(PALE, [0., 45., 137., 24.], 0., 23.);
            s.vault(GLASS, [0., 0., 81., 68.], 20., 27.);
        }
        "smithsonian-institution-building" => {
            s.pitched(RED, [0., 0., 125., 29.], 23.);
            s.belfry(RED, [48., 12., 12., 12.], 0., 37.);
            s.belfry(RED, [-48., 12., 12., 12.], 0., 37.);
            s.belfry(RED, [-8., 9., 12., 12.], 0., 44.);
            s.belfry(RED, [7., 13., 9., 9.], 0., 39.);
        }
        "supreme-court-of-the-united-states" => {
            s.masonry(WHITE, [0., 0., 91., 107.], 0., 23.);
            s.portico(WHITE, [0., 54., 48., 18.], 0., 29.);
            s.stairs([0., 75., 47., 25.], 0., 5.);
        }
        "the-pentagon" => {
            s.pentagon();
        }
        "thomas-jefferson-memorial" => {
            s.oval(PALE, [0., 0., 52., 52.], 0., 4.);
            s.memoriallarge();
            s.portico(WHITE, [0., 24., 25., 12.], 4., 21.);
        }
        "tomb-of-the-unknown-soldier" => {
            s.stairs([0., 0., 21., 16.], 0., 2.);
            s.block(WHITE, [0., 0., 4., 3.], 2., 4.);
            s.block(WHITE, [5., 0., 2., 2.], 2., 2.6);
            s.block(WHITE, [-5., 0., 2., 2.], 2., 2.6);
        }
        "united-states-holocaust-memorial-museum" => {
            s.masonry(BRICK, [0., 0., 82., 52.], 0., 21.);
            s.masonry(STONE, [29., 17., 21., 22.], 0., 26.);
            s.masonry(STONE, [-29., 17., 21., 22.], 0., 26.);
            s.barrel(GLASS, [0., 0., 21., 52.], 21., 28.);
        }
        "vietnam-veterans-memorial" => {
            s.wall();
        }
        "washington-national-cathedral" => {
            s.nave(STONE, [0., 0., 82., 156.], 49.);
            s.belfry(STONE, [15., 67., 15., 15.], 0., 71.);
            s.belfry(STONE, [-15., 67., 15., 15.], 0., 71.);
            s.belfry(PALE, [0., -25., 21., 21.], 0., 92.);
        }
        "washington-union-station" => {
            s.masonry(WHITE, [0., 0., 189., 47.], 0., 24.);
            s.barrel(METAL, [0., 0., 61., 59.], 19., 39.);
            s.gate(PALE, [0., 24., 58., 9.], 0., 28.);
            s.portico(PALE, [59., 24., 56., 9.], 0., 19.);
            s.portico(PALE, [-59., 24., 56., 9.], 0., 19.);
        }
        "watergate-complex" => {
            s.drum(WHITE, [51., 37., 84., 46.], 0., 36.);
            s.drum(WHITE, [-51., 37., 84., 46.], 0., 36.);
            s.drum(PALE, [0., -33., 114., 51.], 0., 39.);
            s.lawn(GRASS, [0., 0., 43., 49.], 0., 1.);
        }
        "white-house" => {
            s.masonry(WHITE, [0., 0., 51., 26.], 0., 18.);
            s.portico(WHITE, [0., 15., 22., 7.], 0., 18.);
            s.drum(WHITE, [0., -12., 18., 11.], 0., 16.);
            s.masonry(WHITE, [40., 0., 29., 12.], 0., 9.);
            s.masonry(WHITE, [-40., 0., 29., 12.], 0., 9.);
        }
        "world-war-ii-memorial" => {
            s.pool(WATER, [0., 0., 67., 42.], 0., 1.2);
            s.gate(PALE, [44., 0., 9., 8.], 0., 13.);
            s.gate(PALE, [-44., 0., 9., 8.], 0., 13.);
            s.pillars();
        }
        _ => return None,
    }
    Some(())
}
