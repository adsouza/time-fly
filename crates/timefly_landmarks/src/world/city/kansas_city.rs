use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "arthur-bryants-barbeque" => {
            s.masonry(BRICK, [0., 0., 33., 19.], 0., 8.);
            s.block(RED, [0., 10., 24., 3.], 4., 5.);
            s.block(WHITE, [7., 9., 8., 1.], 8., 10.);
        }
        "community-bookshelf" => {
            s.masonry(PALE, [0., 0., 48., 24.], 0., 10.);
            s.books();
        }
        "country-club-plaza" => {
            s.pitched(SAND, [0., 0., 81., 29.], 16.);
            s.dial(ROSE, [27., 8., 11., 11.], 0., 40.);
            s.gate(PALE, [12., 14., 11., 6.], 0., 9.);
            s.gate(PALE, [-12., 14., 11., 6.], 0., 9.);
            s.pool(WATER, [0., 33., 18., 18.], 0., 1.);
        }
        "cpkc-stadium" => {
            s.field(COPPER, [0., 0., 124., 166.], 0., 19.);
            s.barrel(WHITE, [51., 0., 24., 131.], 18., 25.);
            s.barrel(WHITE, [-51., 0., 24., 131.], 18., 25.);
            s.masonry(RED, [0., 76., 58., 17.], 0., 21.);
        }
        "joes-kansas-city-bar-b-que" => {
            s.masonry(WHITE, [0., 0., 26., 17.], 0., 6.);
            s.block(RED, [0., 9., 29., 4.], 4., 5.);
            s.block(WHITE, [0., 20., 24., 18.], 4., 5.);
            s.block(RED, [9., 26., 1., 1.], 0., 4.);
            s.block(RED, [-9., 26., 1., 1.], 0., 4.);
        }
        "kauffman-center-for-the-performing-arts" => {
            s.drum(METAL, [27., 0., 51., 66.], 0., 22.);
            s.drum(METAL, [-27., 0., 51., 66.], 0., 22.);
            s.sail(WHITE, [28., 0., 58., 69.], 19., 49.);
            s.sail(WHITE, [-28., 0., 58., 69.], 19., 49.);
            s.curtain(GLASS, [0., 31., 109., 21.], 0., 24.);
        }
        "kauffman-stadium" => {
            s.ballpark(BLUE, [0., 0., 197., 181.], 0., 27.);
            s.block(DARK, [0., -81., 32., 4.], 18., 47.);
            s.block(GOLD, [0., -81., 36., 6.], 47., 50.);
            s.pool(WATER, [45., -55., 49., 9.], 0., 1.);
            s.pool(WATER, [-45., -55., 49., 9.], 0., 1.);
        }
        "kc-wheel" => {
            s.wheel(RED, [0., 0., 45., 19.], 0., 46.);
            s.block(PALE, [0., 0., 38., 29.], 0., 1.);
        }
        "national-wwi-museum-and-memorial" => {
            s.masonry(SAND, [0., 0., 109., 55.], 0., 14.);
            s.drum(SAND, [0., 0., 11., 11.], 14., 77.);
            s.oval(STONE, [0., 0., 14., 14.], 77., 81.);
            s.masonry(PALE, [40., 0., 26., 32.], 14., 24.);
            s.masonry(PALE, [-40., 0., 26., 32.], 14., 24.);
        }
        "negro-leagues-baseball-museum" => {
            s.masonry(BRICK, [0., 0., 84., 33.], 0., 13.);
            s.curtain(GLASS, [0., 12., 27., 13.], 0., 17.);
            s.gate(PALE, [0., 18., 13., 5.], 0., 10.);
        }
        "nelson-atkins-museum-of-art" => {
            s.masonry(PALE, [0., 0., 152., 56.], 0., 25.);
            s.portico(SAND, [0., 29., 57., 12.], 0., 26.);
            s.stairs([0., 47., 59., 24.], 0., 7.);
            s.masonry(WHITE, [-94., 3., 22., 69.], 0., 21.);
        }
        "one-park-place" => {
            s.curtain(TILE, [0., 0., 69., 28.], 0., 98.);
            s.block(METAL, [0., 0., 71., 31.], 98., 102.);
            s.masonry(SAND, [0., 0., 87., 42.], 0., 9.);
        }
        "starlight" => {
            s.masonry(BRICK, [0., 0., 59., 26.], 0., 29.);
            s.belfry(BRICK, [25., 9., 9., 9.], 0., 43.);
            s.belfry(BRICK, [-25., 9., 9., 9.], 0., 43.);
            s.gate(STONE, [0., 14., 33., 9.], 0., 25.);
            s.oval(STONE, [0., 58., 85., 76.], 0., 2.);
        }
        "sporting-park" => {
            s.field(BLUE, [0., 0., 145., 182.], 0., 21.);
            s.block(METAL, [59., 0., 32., 144.], 21., 27.);
            s.block(METAL, [-59., 0., 32., 144.], 21., 27.);
            s.block(WHITE, [0., -78., 101., 23.], 20., 26.);
        }
        "union-station" => {
            s.pitched(SAND, [0., 0., 187., 54.], 29.);
            s.barrel(METAL, [0., 0., 53., 66.], 25., 41.);
            s.gate(PALE, [0., 27., 46., 9.], 0., 31.);
            s.gate(PALE, [43., 27., 27., 9.], 0., 27.);
            s.gate(PALE, [-43., 27., 27., 9.], 0., 27.);
        }
        "western-auto-sign" => {
            s.drum(BRICK, [0., 0., 46., 21.], 0., 38.);
            s.truss(DARK, [14., 0., 3., 4.], 38., 51.);
            s.truss(DARK, [-14., 0., 3., 4.], 38., 51.);
            s.block(RED, [0., 0., 38., 1.], 46., 55.);
            s.oval(WHITE, [0., 0., 33., 2.], 44., 46.);
        }
        _ => return None,
    }
    Some(())
}
