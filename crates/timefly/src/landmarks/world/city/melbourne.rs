use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "aami-park" => {
            s.field(WHITE, [0., 0., 142., 186.], 0., 23.);
            s.bubbles();
        }
        _ => return None,
    }
    Some(())
}
