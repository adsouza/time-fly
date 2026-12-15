use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "gerald-d-hines-waterwall-park" => {
            s.cascade();
            s.pool(WATER, [0., 0., 44., 36.], 0., 1.);
            s.gate(SAND, [0., 21., 25., 6.], 0., 11.);
        }
        "shell-energy-stadium" => {
            s.field(ROSE, [0., 0., 148., 179.], 0., 24.);
            s.barrel(METAL, [61., 0., 33., 135.], 22., 32.);
            s.barrel(METAL, [-61., 0., 33., 135.], 22., 32.);
            s.block(TILE, [0., -79., 88., 19.], 21., 26.);
        }
        "space-center-houston" => {
            s.masonry(WHITE, [0., 0., 112., 65.], 0., 19.);
            s.barrel(BLUE, [0., 25., 26., 42.], 11., 25.);
            s.oval(WHITE, [2., 62., 71., 11.], 0., 9.);
            s.shard(WHITE, [31., 62., 7., 7.], 0., 23.);
        }
        "toyota-center" => {
            s.arena(RED, [0., 0., 147., 173.], 0., 40.);
            s.masonry(PALE, [0., 77., 123., 24.], 0., 23.);
            s.gate(METAL, [0., 88., 42., 7.], 0., 26.);
        }
        "williams-tower" => {
            s.curtain(GLASS, [0., 0., 57., 52.], 0., 193.);
            s.curtain(GLASS, [0., 0., 44., 41.], 193., 248.);
            s.shard(GLASS, [0., 0., 43., 40.], 248., 275.);
        }
        _ => return None,
    }
    Some(())
}
