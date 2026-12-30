use super::super::ny_pools::basins;
use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "candy-colored-lifeguard-towers" => {
            s.lean(ROSE, [10., 0., 4., 4.], 0., 4.);
            s.lean(ROSE, [-10., 0., 4., 4.], 0., 4.);
            s.masonry(BLUE, [0., 0., 5., 4.], 0., 5.);
            s.block(COPPER, [10., 0., 6., 6.], 4., 5.);
            s.block(COPPER, [-10., 0., 6., 6.], 4., 5.);
            s.shard(GOLD, [0., 0., 6., 6.], 5., 7.);
        }
        "chase-stadium" => {
            s.field(BLUE, [0., 0., 133., 176.], 0., 16.);
            s.block(ROSE, [55., 0., 26., 137.], 15., 19.);
            s.block(ROSE, [-55., 0., 26., 137.], 15., 19.);
        }
        "fontainebleau-miami-beach" => {
            s.drum(WHITE, [0., 0., 136., 28.], 0., 51.);
            s.masonry(WHITE, [43., 22., 79., 27.], 0., 36.);
            s.drum(GLASS, [-61., -27., 53., 42.], 0., 102.);
            // Between the hotel and the beach.
            basins::oval(s, [10., -49., 65., 37.]);
        }
        "formula-1-pit-building" => {
            s.curtain(TILE, [0., 0., 232., 22.], 0., 13.);
            s.block(WHITE, [0., 0., 241., 27.], 13., 15.);
            s.masonry(GLASS, [73., 0., 59., 19.], 15., 21.);
        }
        "freedom-tower" => {
            s.masonry(SAND, [0., 0., 52., 32.], 0., 17.);
            s.setback(PALE, [0., 0., 26., 23.], 17., 72.);
            s.rotunda(ROSE, [0., 0., 11., 11.], 72., 78.);
        }
        "joes-stone-crab" => {
            s.pitched(SAND, [0., 0., 45., 24.], 9.);
            s.masonry(BRICK, [11., 11., 14., 9.], 0., 10.);
            s.block(COPPER, [0., 13., 36., 5.8], 3., 4.);
        }
        "kaseya-center" => {
            s.arena(WHITE, [0., 0., 144., 176.], 0., 42.);
            s.drum(GLASS, [15., 77., 66., 27.], 0., 28.);
            s.block(ROSE, [13., 91., 41., 3.], 18., 25.);
        }
        "la-carreta" => {
            s.pitched(SAND, [0., 0., 36., 25.], 8.);
            s.gate(STONE, [11., 12., 7., 4.], 0., 7.);
            s.gate(STONE, [-11., 12., 7., 4.], 0., 7.);
            s.block(RED, [0., 14., 28., 3.], 4., 5.);
        }
        "little-haiti-cultural-complex" => {
            s.pitched(GOLD, [0., 0., 46., 18.], 12.);
            s.pitched(ROSE, [-26., 7., 16., 42.], 11.);
            s.masonry(COPPER, [24., 7., 16., 20.], 0., 13.);
        }
        "loandepot-park" => {
            s.ballpark(WHITE, [0., 0., 195., 208.], 0., 34.);
            s.barrel(METAL, [0., 0., 177., 173.], 36., 65.);
            s.curtain(GLASS, [0., 95., 132., 15.], 0., 35.);
        }
        "miami-beach-convention-center" => {
            s.masonry(WHITE, [0., 0., 224., 223.], 0., 18.);
            s.curtain(GLASS, [0., 107., 212., 23.], 0., 21.);
            s.sail(WHITE, [0., 97., 163., 38.], 11., 25.);
        }
        "miami-tower" => {
            s.drum(GLASS, [0., 0., 69., 52.], 0., 77.);
            s.drum(GLASS, [-5., 0., 60., 46.], 77., 133.);
            s.drum(GLASS, [-11., 0., 48., 38.], 133., 191.);
        }
        "nu-stadium" => {
            s.field(ROSE, [0., 0., 170., 202.], 0., 26.);
            s.ring(WHITE, Vec2::new(0., 0.), [69., 92.], 25., 32.);
            s.barrel(WHITE, [73., 0., 26., 114.], 22., 34.);
            s.barrel(WHITE, [-73., 0., 26., 114.], 22., 34.);
        }
        "the-fillmore-miami-beach-at-the-jackie-gleason-theater" => {
            s.masonry(WHITE, [0., 0., 62., 53.], 0., 17.);
            s.masonry(SAND, [0., 23., 43., 12.], 0., 21.);
            s.block(RED, [0., 30., 32., 5.], 5., 7.);
        }
        "versailles-restaurant" => {
            s.pitched(PALE, [0., 0., 45., 21.], 8.);
            s.masonry(WHITE, [0., 10., 16., 8.], 0., 10.);
            s.block(COPPER, [14., 11., 14., 4.], 4., 5.);
            s.block(COPPER, [-14., 11., 14., 4.], 4., 5.);
        }
        "vizcaya-museum-gardens" => {
            s.pitched(SAND, [24., 0., 13., 51.], 16.);
            s.pitched(SAND, [-24., 0., 13., 51.], 16.);
            s.pitched(SAND, [0., 17., 56., 17.], 19.);
            s.pitched(SAND, [0., -17., 56., 17.], 17.);
            s.lawn(GRASS, [0., 58., 69., 58.], 0., 1.);
        }
        _ => return None,
    }
    Some(())
}
