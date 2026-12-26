use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "pike-place-market" => {
            s.pitched(BRICK, [0., 0., 127., 25.], 12.);
            s.dial(RED, [36., 11., 6., 6.], 0., 17.);
            s.block(RED, [16., 11., 32., 2.], 12., 15.);
        }
        _ => return None,
    }
    Some(())
}
