use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "munich-cathedral" => {
            s.pitched(BRICK, [0., 0., 39., 107.], 44.);
            s.masonry(BRICK, [12., 45., 13., 13.], 0., 86.);
            s.masonry(BRICK, [-12., 45., 13., 13.], 0., 86.);
            s.rotunda(COPPER, [12., 45., 14., 14.], 86., 99.);
            s.rotunda(COPPER, [-12., 45., 14., 14.], 86., 99.);
        }
        _ => return None,
    }
    Some(())
}
