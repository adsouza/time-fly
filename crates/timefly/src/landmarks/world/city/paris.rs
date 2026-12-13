use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "accor-arena" => {
            s.bercy();
        }
        "adidas-arena" => {
            s.masonry(TILE, [0., 0., 132., 98.], 0., 22.);
            s.curtain(GLASS, [0., 46., 131., 15.], 0., 14.);
            s.block(METAL, [0., 0., 146., 109.], 22., 26.);
        }
        "apple-champs-elysees" => {
            s.pitched(PALE, [0., 0., 29., 38.], 24.);
            s.curtain(GLASS, [0., 18., 21., 6.], 0., 7.);
            s.rotunda(METAL, [10., 15., 7., 7.], 22., 28.);
            s.rotunda(METAL, [-10., 15., 7., 7.], 22., 28.);
        }
        _ => return None,
    }
    Some(())
}
