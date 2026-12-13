use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "ann-w-richards-congress-avenue-bridge" => {
            s.arcades(SAND, [0., 0., 290., 26.], 0., 15., 6);
            s.block(STONE, [101., 0., 8., 31.], 0., 18.);
            s.block(STONE, [-101., 0., 8., 31.], 0., 18.);
        }
        "apple-domain-northside" => {
            s.curtain(GLASS, [0., 0., 31., 34.], 0., 8.);
            s.block(METAL, [0., 0., 35., 39.], 8., 9.);
            s.block(PALE, [16., 0., 2., 35.], 0., 9.);
            s.block(PALE, [-16., 0., 2., 35.], 0., 9.);
        }
        "apple-inc-austin-campus" => {
            s.curtain(GLASS, [47., 0., 54., 82.], 0., 21.);
            s.curtain(GLASS, [-47., 0., 54., 82.], 0., 21.);
            s.masonry(SAND, [0., -41., 139., 22.], 0., 15.);
            s.lawn(GRASS, [0., 0., 37., 67.], 0., 1.);
        }
        "apple-inc-parmer-lane-campus" => {
            s.curtain(METAL, [84., 0., 127., 42.], 0., 24.);
            s.curtain(METAL, [-84., 0., 127., 42.], 0., 24.);
            s.curtain(GLASS, [86., 71., 112., 38.], 0., 23.);
            s.curtain(GLASS, [-86., 71., 112., 38.], 0., 23.);
            s.lawn(GRASS, [0., 33., 57., 111.], 0., 1.);
            s.block(WHITE, [84., 0., 135., 48.], 24., 25.);
            s.block(WHITE, [-84., 0., 135., 48.], 24., 25.);
        }
        _ => return None,
    }
    Some(())
}
