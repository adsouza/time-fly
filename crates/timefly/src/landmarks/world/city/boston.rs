use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "200-clarendon-street" => {
            s.curtain(GLASS, [0., 0., 92., 32.], 0., 241.);
            s.block(TILE, [22., 0., 5., 33.], 0., 240.);
        }
        "boston-city-hall" => {
            s.masonry(BRICK, [0., 0., 84., 68.], 0., 11.);
            s.masonry(STONE, [0., 0., 57., 55.], 11., 23.);
            s.masonry(STONE, [0., 0., 93., 76.], 23., 38.);
            s.block(STONE, [32., 2., 9., 51.], 9., 23.);
            s.block(STONE, [-32., 2., 9., 51.], 9., 23.);
        }
        "boston-public-library" => {
            s.masonry(SAND, [34., 0., 19., 69.], 0., 23.);
            s.masonry(SAND, [-34., 0., 19., 69.], 0., 23.);
            s.masonry(PALE, [0., 25., 86., 22.], 0., 24.);
            s.masonry(PALE, [0., -25., 86., 18.], 0., 24.);
            s.gate(PALE, [0., 37., 23., 6.], 0., 18.);
        }
        _ => return None,
    }
    Some(())
}
