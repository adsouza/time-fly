use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "accor-stadium" => {
            s.field(WHITE, [0., 0., 217., 265.], 0., 35.);
            s.barrel(METAL, [87., 0., 54., 217.], 34., 56.);
            s.barrel(METAL, [-87., 0., 54., 217.], 34., 56.);
            s.truss(WHITE, [93., 69., 9., 9.], 0., 76.);
            s.truss(WHITE, [-93., 69., 9., 9.], 0., 76.);
        }
        "allianz-stadium" => {
            s.field(GLASS, [0., 0., 181., 219.], 0., 34.);
            s.sail(WHITE, [68., 0., 58., 171.], 29., 46.);
            s.sail(WHITE, [-68., 0., 58., 171.], 29., 46.);
            s.ring(WHITE, Vec2::new(0., 0.), [71., 90.5], 33., 37.);
        }
        "anzac-memorial" => {
            s.setback(PALE, [0., 0., 32., 32.], 0., 30.);
            s.stairs([0., 23., 23., 17.], 0., 5.);
            s.pool(WATER, [0., 78., 26., 89.], 0., 1.);
        }
        "art-gallery" => {
            s.masonry(SAND, [0., 0., 92., 42.], 0., 21.);
            s.portico(PALE, [0., 23., 37., 13.], 0., 23.);
            s.masonry(PALE, [35., 10., 21., 21.], 0., 24.);
            s.masonry(PALE, [-35., 10., 21., 21.], 0., 24.);
        }
        "parliament-house" => {
            s.pitched(PALE, [0., 0., 59., 22.], 14.);
            s.portico(WHITE, [0., 12., 46., 6.], 0., 12.);
            s.masonry(SAND, [32., 1., 13., 23.], 0., 16.);
            s.masonry(SAND, [-32., 1., 13., 23.], 0., 16.);
        }
        "queen-victoria-building" => {
            s.pitched(SAND, [0., 0., 186., 28.], 25.);
            s.rotunda(COPPER, [0., 0., 19., 19.], 25., 46.);
            s.rotunda(COPPER, [86., 6., 10., 10.], 22., 32.);
            s.rotunda(COPPER, [-86., 6., 10., 10.], 22., 32.);
            s.rotunda(COPPER, [86., -6., 10., 10.], 22., 32.);
            s.rotunda(COPPER, [-86., -6., 10., 10.], 22., 32.);
        }
        "state-library-of-new-south-wales" => {
            s.masonry(PALE, [0., 0., 69., 39.], 0., 21.);
            s.portico(SAND, [0., 23., 44., 9.], 0., 24.);
            s.masonry(WHITE, [9., -23., 43., 17.], 0., 23.);
        }
        "sydney-cricket-ground" => {
            s.field(COPPER, [0., 0., 188., 211.], 0., 21.);
            s.barrel(WHITE, [77., 0., 34., 92.], 20., 35.);
            s.barrel(WHITE, [-77., 0., 34., 92.], 20., 35.);
            s.pitched(COPPER, [0., 96., 44., 18.], 31.);
        }
        "sydney-observatory" => {
            s.pitched(SAND, [0., 0., 24., 14.], 11.);
            s.rotunda(METAL, [9., 4., 8., 8.], 9., 16.);
            s.rotunda(METAL, [-9., 4., 8., 8.], 9., 16.);
            s.dial(SAND, [0., 4., 5., 5.], 0., 18.);
        }
        "sydney-town-hall" => {
            s.pitched(SAND, [0., 0., 79., 44.], 29.);
            s.portico(PALE, [0., 24., 41., 9.], 0., 24.);
            s.dial(SAND, [0., 14., 12., 12.], 0., 57.);
            s.rotunda(TILE, [31., 13., 8., 8.], 24., 37.);
            s.rotunda(TILE, [-31., 13., 8., 8.], 24., 37.);
        }
        "taronga-zoo" => {
            s.pitched(SAND, [0., 0., 39., 15.], 11.);
            s.gate(PALE, [0., 7., 13., 8.], 0., 14.);
            s.rotunda(COPPER, [16., 5., 7., 7.], 9., 15.);
            s.rotunda(COPPER, [-16., 5., 7., 7.], 9., 15.);
            s.lawn(GRASS, [0., -32., 71., 41.], 0., 1.);
        }
        _ => return None,
    }
    Some(())
}
