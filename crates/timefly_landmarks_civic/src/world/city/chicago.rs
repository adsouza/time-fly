use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "875-north-michigan-avenue" => {
            s.hancock();
        }
        "apple-michigan-avenue" => {
            s.curtain(GLASS, [0., 0., 44., 30.], 0., 9.);
            s.block(METAL, [0., 0., 50., 36.], 9., 10.);
            s.stairs([0., 24., 50., 23.], 0., 5.);
        }
        "art-institute-of-chicago" => {
            s.masonry(SAND, [0., 0., 141., 48.], 0., 22.);
            s.portico(PALE, [0., 28., 43., 13.], 0., 25.);
            s.statue(COPPER, [25., 38., 4., 5.], 0., 5.);
            s.statue(COPPER, [-25., 38., 4., 5.], 0., 5.);
        }
        "dusable-black-history-museum-and-education-center" => {
            s.pitched(BRICK, [0., 0., 65., 26.], 17.);
            s.portico(PALE, [0., 14., 27., 8.], 0., 16.);
            s.pitched(BRICK, [25., 3., 17., 21.], 21.);
            s.pitched(BRICK, [-25., 3., 17., 21.], 21.);
        }
        "field-museum" => {
            s.masonry(PALE, [0., 0., 186., 92.], 0., 27.);
            s.portico(PALE, [0., 48., 65., 17.], 0., 32.);
            s.barrel(METAL, [0., 0., 35., 73.], 26., 34.);
            s.stairs([0., 70., 68., 27.], 0., 6.);
        }
        "frederick-c-robie-house" => {
            s.masonry(BRICK, [0., 0., 48., 12.], 0., 7.);
            s.block(TILE, [0., 0., 55., 16.], 7., 8.);
            s.masonry(BRICK, [1., 0., 26., 10.], 8., 11.);
            s.block(TILE, [1., 0., 33., 14.], 11., 12.);
            s.block(BRICK, [-5., 1., 5., 5.], 0., 14.);
        }
        "millennium-park" => {
            s.lawn(GRASS, [0., 0., 133., 119.], 0., 1.);
            s.oval(METAL, [0., 34., 21., 13.], 1., 9.);
            s.vault(METAL, [0., 34., 23., 15.], 8., 11.);
            s.sail(METAL, [0., -39., 54., 39.], 0., 32.);
            s.sail(WHITE, [22., -17., 31., 29.], 0., 26.);
            s.sail(WHITE, [-22., -17., 31., 29.], 0., 26.);
        }
        "willis-tower" => {
            s.willis();
        }
        _ => return None,
    }
    Some(())
}
