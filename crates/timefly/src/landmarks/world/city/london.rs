use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "110-the-queens-walk" => {
            s.drum(GLASS, [0., 0., 45., 39.], 0., 19.);
            s.drum(GLASS, [4., 0., 43., 37.], 19., 34.);
            s.drum(GLASS, [9., 0., 39., 35.], 34., 45.);
        }
        "abbey-road" => {
            s.block(TILE, [0., 0., 16., 47.], 0., 0.7);
            s.zebra();
        }
        "adelphi-theatre" => {
            s.masonry(PALE, [0., 0., 20., 44.], 0., 19.);
            s.block(DARK, [0., 23., 21., 3.], 5., 7.);
            s.block(GOLD, [0., 23., 4., 2.], 7., 18.);
        }
        "albert-memorial" => {
            s.stairs([0., 0., 22., 19.], 0., 4.);
            s.belfry(GOLD, [5., 4., 2., 2.], 4., 28.);
            s.belfry(GOLD, [-5., 4., 2., 2.], 4., 28.);
            s.belfry(GOLD, [5., -4., 2., 2.], 4., 28.);
            s.belfry(GOLD, [-5., -4., 2., 2.], 4., 28.);
            s.statue(GOLD, [0., 0., 5., 5.], 4., 12.);
            s.shard(GOLD, [0., 0., 14., 14.], 18., 54.);
            s.block(STONE, [0., 0., 13., 13.], 16., 18.);
        }
        "aldwych-theatre" => {
            s.masonry(PALE, [0., 0., 27., 43.], 0., 23.);
            s.portico(WHITE, [0., 23., 19., 4.], 0., 19.);
            s.rotunda(TILE, [10., 19., 5., 5.], 22., 29.);
            s.rotunda(TILE, [-10., 19., 5., 5.], 22., 29.);
        }
        "apple-covent-garden" => {
            s.masonry(BRICK, [0., 0., 35., 27.], 0., 17.);
            s.gate(SAND, [10., 14., 9., 3.], 0., 9.);
            s.gate(SAND, [-10., 14., 9., 3.], 0., 9.);
            s.gate(SAND, [0., 14., 9., 3.], 0., 9.);
        }
        "apple-regent-street" => {
            s.masonry(WHITE, [0., 0., 32., 36.], 0., 23.);
            s.portico(PALE, [0., 18., 29., 4.], 0., 22.);
            s.curtain(GLASS, [0., 21., 25., 2.], 0., 7.);
        }
        "battersea-power-station" => {
            s.masonry(BRICK, [0., 0., 152., 166.], 0., 41.);
            s.masonry(BRICK, [0., 0., 65., 161.], 0., 55.);
            s.chimney();
        }
        "british-museum" => {
            s.masonry(SAND, [71., 0., 33., 131.], 0., 24.);
            s.masonry(SAND, [-71., 0., 33., 131.], 0., 24.);
            s.masonry(PALE, [0., 58., 176., 31.], 0., 24.);
            s.masonry(PALE, [0., -59., 174., 29.], 0., 23.);
            s.portico(PALE, [0., 79., 72., 15.], 0., 25.);
            s.drum(STONE, [0., 0., 44., 44.], 0., 21.);
            s.vault(GLASS, [0., 0., 126., 102.], 15., 28.);
        }
        "bt-tower" => {
            s.drum(METAL, [0., 0., 15., 15.], 0., 110.);
            s.drum(GLASS, [0., 0., 23., 23.], 110., 158.);
            s.needle(METAL, [0., 0., 7., 10.], 158., 189.);
        }
        "buckingham-palace" => {
            s.masonry(PALE, [42., 0., 24., 99.], 0., 22.);
            s.masonry(PALE, [-42., 0., 24., 99.], 0., 22.);
            s.masonry(PALE, [0., 43., 108., 22.], 0., 25.);
            s.masonry(SAND, [0., -43., 102., 22.], 0., 21.);
            s.portico(WHITE, [0., 56., 28., 6.], 0., 26.);
        }
        "eventim-apollo" => {
            s.masonry(BRICK, [0., 0., 49., 54.], 0., 22.);
            s.drum(SAND, [0., 25., 32., 16.], 0., 16.);
            s.block(RED, [0., 33., 32., 3.], 5., 7.);
        }
        "kensington-palace" => {
            s.pitched(BRICK, [36., 0., 18., 76.], 22.);
            s.pitched(BRICK, [-36., 0., 18., 76.], 22.);
            s.pitched(BRICK, [0., 25., 73., 26.], 25.);
            s.masonry(BRICK, [0., -24., 41., 24.], 0., 21.);
            s.lawn(GRASS, [0., 64., 58., 37.], 0., 1.);
        }
        "kings-cross-station" => {
            s.barrel(METAL, [17., -5., 33., 206.], 5., 25.);
            s.barrel(METAL, [-17., -5., 33., 206.], 5., 25.);
            s.masonry(BRICK, [17., 96., 34., 9.], 0., 19.);
            s.masonry(BRICK, [-17., 96., 34., 9.], 0., 19.);
            s.dial(SAND, [0., 96., 8., 8.], 0., 37.);
            s.vault(GLASS, [-49., 55., 49., 70.], 2., 18.);
        }
        "marble-arch" => {
            s.gate(WHITE, [0., 0., 12., 7.], 0., 14.);
            s.gate(WHITE, [9., 0., 6., 7.], 0., 12.);
            s.gate(WHITE, [-9., 0., 6., 7.], 0., 12.);
        }
        "millennium-bridge" => {
            s.span(METAL, [0., 0., 325., 5.], 0., 12.);
            s.block(METAL, [72., 0., 14., 10.], 0., 9.);
            s.block(METAL, [-72., 0., 14., 10.], 0., 9.);
        }
        _ => return None,
    }
    Some(())
}
