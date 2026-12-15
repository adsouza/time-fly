use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "ebenezer-baptist-church" => {
            s.pitched(BRICK, [0., 0., 18., 37.], 14.);
            s.masonry(BRICK, [7., 15., 5., 6.], 0., 19.);
            s.masonry(BRICK, [-7., 15., 5., 6.], 0., 19.);
            s.gate(WHITE, [0., 18., 8., 3.], 0., 9.);
        }
        "truist-park" => {
            s.ballpark(BRICK, [0., 0., 201., 194.], 0., 34.);
            s.masonry(BRICK, [0., 77., 139., 32.], 0., 42.);
            s.block(METAL, [73., 22., 40., 89.], 31., 39.);
            s.block(METAL, [-73., 22., 40., 89.], 31., 39.);
            s.block(TILE, [0., -86., 74., 5.], 28., 45.);
        }
        "world-of-coca-cola" => {
            s.masonry(RED, [0., 0., 69., 38.], 0., 16.);
            s.drum(GLASS, [23., 17., 22., 22.], 0., 29.);
            s.shard(METAL, [23., 17., 22., 22.], 29., 38.);
        }
        _ => return None,
    }
    Some(())
}
