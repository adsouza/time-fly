use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "apple-piazza-liberty" => {
            s.stairs([0., 0., 26., 29.], 0., 5.);
            s.curtain(GLASS, [0., -11., 16., 4.], 0., 9.);
            s.block(WATER, [0., 17., 23., 5.], 0., 1.);
        }
        "milan-cathedral" => {
            s.nave(WHITE, [0., 0., 91., 158.], 51.);
            s.belfry(WHITE, [0., -29., 17., 17.], 0., 108.);
            s.belfry(PALE, [27., 68., 9., 9.], 0., 61.);
            s.belfry(PALE, [-27., 68., 9., 9.], 0., 61.);
            s.milan();
        }
        "sforza-castle" => {
            s.masonry(BRICK, [68., 0., 17., 144.], 0., 18.);
            s.masonry(BRICK, [-68., 0., 17., 144.], 0., 18.);
            s.masonry(BRICK, [0., 66., 131., 16.], 0., 18.);
            s.masonry(BRICK, [0., -66., 131., 16.], 0., 18.);
            s.drum(RED, [68., 66., 23., 23.], 0., 31.);
            s.drum(RED, [-68., 66., 23., 23.], 0., 31.);
            s.dial(BRICK, [0., 66., 17., 17.], 0., 69.);
        }
        _ => return None,
    }
    Some(())
}
