use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "canada-place" => {
            s.span(PALE, [0., 0., 221., 77.], 0., 9.);
            s.masonry(PALE, [0., 0., 187., 54.], 9., 19.);
            s.sails();
        }
        "capilano-suspension-bridge" => {
            s.capilano();
        }
        "dr-sun-yat-sen-classical-chinese-garden" => {
            s.pool(WATER, [0., 0., 37., 34.], 0., 1.);
            s.pavilion([0., -19., 23., 15.], 0., 7.41, TILE);
            s.pavilion([18., 8., 11., 9.], 0., 5.56, TILE);
            s.pavilion([-18., 8., 11., 9.], 0., 5.56, TILE);
            s.span(STONE, [0., 0., 26., 3.], 0., 2.);
        }
        "gastown-steam-clock" => {
            s.dial(DARK, [0., 0., 1.5, 1.5], 0., 5.);
            s.needle(GOLD, [0., 0., 0.3, 0.6], 5., 6.);
        }
        "inukshuk" => {
            s.block(STONE, [1., 0., 1., 1.], 0., 2.);
            s.block(STONE, [-1., 0., 1., 1.], 0., 2.);
            s.block(STONE, [0., 0., 3., 2.], 2., 3.);
            s.block(STONE, [0., 0., 5., 1.], 3., 4.);
            s.oval(STONE, [0., 0., 2., 1.], 4., 6.);
        }
        "richmond-olympic-oval" => {
            s.curtain(GLASS, [0., 0., 106., 188.], 0., 13.);
            s.barrel(SAND, [0., 0., 114., 197.], 13., 29.);
            s.block(METAL, [0., 91., 117., 22.], 12., 17.);
        }
        "rogers-arena" => {
            s.arena(TILE, [0., 0., 138., 162.], 0., 33.);
            s.curtain(GLASS, [0., 72., 117., 17.], 0., 24.);
            s.block(RED, [0., 81., 72., 3.], 22., 27.);
        }
        "science-world" => {
            s.drum(PALE, [0., 0., 64., 62.], 0., 13.);
            s.globe(METAL, [0., 0., 47., 47.], 6., 47.);
            s.masonry(GLASS, [23., 27., 31., 23.], 0., 9.);
        }
        "totem-poles-in-stanley-park" => {
            s.needle(BRICK, [-9., 0., 2., 3.], 0., 12.);
            s.needle(DARK, [-4., 3., 2., 4.], 0., 9.);
            s.needle(COPPER, [0., 1., 2., 3.], 0., 13.);
            s.needle(RED, [5., 0., 2., 4.], 0., 11.);
            s.needle(BRICK, [10., -3., 2., 4.], 0., 14.);
            s.block(RED, [0., 1., 6., 1.], 8., 9.);
        }
        "vancouver-convention-centre" => {
            s.curtain(GLASS, [0., 0., 161., 113.], 0., 25.);
            s.block(GRASS, [0., 0., 174., 127.], 25., 27.);
            s.lean(GLASS, [53., -13., 48., 61.], 0., 36.);
        }
        "vancouver-house" => {
            s.lean(WHITE, [0., 0., 43., 35.], 0., 150.);
            s.curtain(GLASS, [3., 0., 28., 36.], 61., 133.);
            s.block(METAL, [7., 0., 45., 37.], 146., 150.);
        }
        "vancouver-lookout" => {
            s.drum(STONE, [0., 0., 26., 26.], 0., 118.);
            s.drum(GLASS, [0., 0., 41., 41.], 118., 145.);
            s.needle(METAL, [0., 0., 4., 9.], 145., 168.);
        }
        _ => return None,
    }
    Some(())
}
