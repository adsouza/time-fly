use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "african-american-museum" => {
            s.masonry(PALE, [0., 0., 52., 36.], 0., 14.);
            s.rotunda(METAL, [0., 12., 19., 19.], 11., 23.);
            s.gate(SAND, [16., 16., 8., 5.], 0., 13.);
            s.gate(SAND, [-16., 16., 8., 5.], 0., 13.);
        }
        "american-airlines-center" => {
            s.masonry(BRICK, [0., 0., 146., 181.], 0., 32.);
            s.barrel(WHITE, [0., 0., 126., 151.], 31., 48.);
            s.gate(SAND, [0., 91., 58., 9.], 0., 25.);
        }
        "dallas-museum-of-art" => {
            s.masonry(PALE, [0., 0., 121., 63.], 0., 19.);
            s.barrel(GLASS, [23., 3., 25., 76.], 17., 27.);
            s.masonry(SAND, [49., -19., 31., 42.], 0., 24.);
            s.masonry(SAND, [-49., -19., 31., 42.], 0., 24.);
        }
        _ => return None,
    }
    Some(())
}
