use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "arizona-state-capitol" => {
            s.masonry(STONE, [0., 0., 57., 28.], 0., 18.);
            s.rotunda(BRICK, [0., 0., 16., 16.], 17., 37.);
            s.portico(PALE, [0., 15., 21., 8.], 0., 19.);
            s.statue(GOLD, [0., 0., 3., 3.], 37., 41.);
        }
        _ => return None,
    }
    Some(())
}
