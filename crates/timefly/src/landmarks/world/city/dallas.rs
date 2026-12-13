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
        "dealey-plaza-monument" => {
            s.lawn(GRASS, [0., 0., 63., 55.], 0., 1.);
            s.column(WHITE, [0., 0., 5., 5.], 0., 17.);
            s.gate(WHITE, [19., 13., 17., 6.], 0., 8.);
            s.gate(WHITE, [-19., 13., 17., 6.], 0., 8.);
        }
        "perot-museum-of-nature-and-science" => {
            s.masonry(STONE, [0., 0., 56., 57.], 0., 52.);
            s.lean(GLASS, [2., 29., 51., 9.], 10., 35.);
            s.block(METAL, [0., 0., 76., 77.], 6., 9.);
            s.masonry(STONE, [0., 0., 54., 64.], 0., 7.);
        }
        "reunion-tower" => {
            s.drum(STONE, [7., 0., 5., 5.], 0., 134.);
            s.drum(STONE, [-7., 0., 5., 5.], 0., 134.);
            s.drum(STONE, [0., -7., 5., 5.], 0., 134.);
            s.globe(GLASS, [0., 0., 37., 37.], 134., 171.);
        }
        "sixth-floor-museum" => {
            s.masonry(BRICK, [0., 0., 33., 32.], 0., 27.);
            s.masonry(RED, [-9., -11., 12., 8.], 27., 31.);
            s.block(WHITE, [0., 0., 36., 35.], 27., 28.);
        }
        _ => return None,
    }
    Some(())
}
