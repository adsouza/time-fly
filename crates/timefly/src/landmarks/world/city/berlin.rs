use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "berlin-cathedral" => {
            s.masonry(STONE, [0., 0., 69., 67.], 0., 34.);
            s.rotunda(COPPER, [0., 0., 37., 37.], 34., 84.);
            s.rotunda(COPPER, [27., 25., 14., 14.], 33., 59.);
            s.rotunda(COPPER, [-27., 25., 14., 14.], 33., 59.);
            s.rotunda(COPPER, [27., -25., 14., 14.], 33., 55.);
            s.rotunda(COPPER, [-27., -25., 14., 14.], 33., 55.);
            s.needle(GOLD, [0., 0., 3., 5.], 84., 98.);
        }
        _ => return None,
    }
    Some(())
}
