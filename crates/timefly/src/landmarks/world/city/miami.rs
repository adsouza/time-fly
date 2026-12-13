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
            s.pool(WATER, [0., 46., 65., 43.], 0., 1.);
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
            s.block(COPPER, [0., 13., 36., 5.], 3., 4.);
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
        _ => return None,
    }
    Some(())
}
