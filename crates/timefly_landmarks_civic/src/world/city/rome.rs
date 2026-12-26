use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "apple-via-del-corso" => {
            s.pitched(SAND, [0., 0., 51., 39.], 21.);
            s.masonry(PALE, [0., 19., 49., 7.], 0., 18.);
            s.gate(WHITE, [14., 23., 8., 4.], 0., 9.);
            s.gate(WHITE, [-14., 23., 8., 4.], 0., 9.);
            s.gate(WHITE, [0., 23., 11., 3.], 0., 10.);
        }
        "auditorium-parco-della-musica-ennio-morricone" => {
            s.arena(TILE, [46., 12., 43., 74.], 0., 27.);
            s.arena(TILE, [-46., 12., 43., 74.], 0., 27.);
            s.arena(TILE, [0., -37., 57., 84.], 0., 34.);
            s.oval(SAND, [0., 27., 61., 64.], 0., 4.);
        }
        "borghese-gallery" => {
            s.pitched(SAND, [0., 0., 49., 23.], 19.);
            s.masonry(WHITE, [18., 2.4, 14., 19.], 0., 24.);
            s.masonry(WHITE, [-18., 2.4, 14., 19.], 0., 24.);
            s.portico(PALE, [0., 12., 21., 5.], 0., 18.);
        }
        "piazza-del-popolo" => {
            s.oval(STONE, [0., 0., 91., 74.], 0., 0.7);
            s.shard(SAND, [0., 0., 4., 4.], 0., 25.);
            s.pool(WATER, [32., 0., 16., 16.], 0., 1.);
            s.pool(WATER, [-32., 0., 16., 16.], 0., 1.);
            s.statue(PALE, [32., 0., 4., 4.], 1., 6.);
            s.statue(PALE, [-32., 0., 4., 4.], 1., 6.);
        }
        "piazza-navona" => {
            s.block(SAND, [0., 0., 44., 179.], 0., 0.7);
            s.pool(WATER, [0., 0., 25., 25.], 0., 1.1);
            s.shard(SAND, [0., 0., 4., 4.], 0., 25.);
            s.statue(PALE, [5., 0., 4., 4.], 0., 7.);
            s.statue(PALE, [-5., 0., 4., 4.], 0., 7.);
            s.pool(WATER, [0., 59., 16., 16.], 0., 1.);
            s.pool(WATER, [0., -59., 16., 16.], 0., 1.);
        }
        "ponte-santangelo" => {
            s.arcades(SAND, [0., 0., 135., 12.], 0., 10., 5);
            s.statue(PALE, [24., 5., 2., 2.], 10., 14.);
            s.statue(PALE, [-24., 5., 2., 2.], 10., 14.);
            s.statue(PALE, [24., -5., 2., 2.], 10., 14.);
            s.statue(PALE, [-24., -5., 2., 2.], 10., 14.);
            s.statue(PALE, [47., 5., 2., 2.], 10., 14.);
            s.statue(PALE, [-47., 5., 2., 2.], 10., 14.);
            s.statue(PALE, [47., -5., 2., 2.], 10., 14.);
            s.statue(PALE, [-47., -5., 2., 2.], 10., 14.);
        }
        "spanish-steps" => {
            s.stairs([0., 0., 39., 31.], 0., 10.);
            s.stairs([0., -29., 54., 29.], 10., 19.);
            s.stairs([0., -58., 33., 31.], 19., 29.);
        }
        "trevi-fountain" => {
            s.masonry(SAND, [0., 0., 49., 15.], 0., 25.);
            s.gate(WHITE, [0., 10., 17., 8.], 0., 23.);
            s.pool(WATER, [0., 22., 48., 23.], 0., 1.);
            s.statue(WHITE, [0., 15., 7., 6.], 0., 11.);
            s.statue(PALE, [11., 18., 5., 5.], 0., 8.);
            s.statue(PALE, [-11., 18., 5., 5.], 0., 8.);
        }
        _ => return None,
    }
    Some(())
}
