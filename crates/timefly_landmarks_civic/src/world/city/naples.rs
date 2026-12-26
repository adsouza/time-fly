use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "basilica-of-san-francesco-di-paola" => {
            s.drum(WHITE, [0., 0., 47., 47.], 0., 23.);
            s.vault(TILE, [0., 0., 47., 47.], 23., 54.);
            s.portico(PALE, [0., 25., 32., 14.], 0., 29.);
            s.rotunda(TILE, [31., 0., 21., 21.], 0., 30.);
            s.rotunda(TILE, [-31., 0., 21., 21.], 0., 30.);
        }
        "castel-nuovo" => {
            s.masonry(STONE, [0., 0., 71., 57.], 0., 26.);
            s.drum(STONE, [34., 27., 21., 21.], 0., 39.);
            s.drum(STONE, [-34., 27., 21., 21.], 0., 39.);
            s.drum(STONE, [34., -27., 21., 21.], 0., 37.);
            s.drum(STONE, [-34., -27., 21., 21.], 0., 37.);
            s.drum(STONE, [0., 28., 19., 19.], 0., 39.);
            s.gate(PALE, [17., 29., 14., 6.], 0., 29.);
        }
        _ => return None,
    }
    Some(())
}
