use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "almudena-cathedral" => {
            s.nave(SAND, [0., 0., 70., 102.], 37.);
            s.belfry(STONE, [19., 43., 12., 12.], 0., 65.);
            s.belfry(STONE, [-19., 43., 12., 12.], 0., 65.);
            s.rotunda(TILE, [0., -22., 23., 23.], 34., 73.);
            s.portico(PALE, [0., 51., 34., 9.], 0., 32.);
        }
        "kio-towers" => {
            s.kio();
        }
        "museo-del-prado" => {
            s.masonry(PALE, [0., 0., 171., 32.], 0., 21.);
            s.portico(PALE, [0., 19., 41., 12.], 0., 24.);
            s.masonry(SAND, [71., -8., 38., 56.], 0., 24.);
            s.masonry(SAND, [-71., -8., 38., 56.], 0., 24.);
        }
        "museo-nacional-centro-de-arte-reina-sofia" => {
            s.masonry(STONE, [47., 0., 23., 89.], 0., 26.);
            s.masonry(STONE, [-47., 0., 23., 89.], 0., 26.);
            s.masonry(SAND, [0., 33., 110., 24.], 0., 26.);
            s.masonry(SAND, [0., -33., 110., 24.], 0., 26.);
            s.curtain(GLASS, [24., 47., 9., 9.], 0., 32.);
            s.curtain(GLASS, [-24., 47., 9., 9.], 0., 32.);
        }
        "plaza-mayor" => {
            s.pitched(BRICK, [73., 0., 16., 109.], 19.);
            s.pitched(BRICK, [-73., 0., 16., 109.], 19.);
            s.pitched(RED, [0., 49., 136., 14.], 19.);
            s.pitched(RED, [0., -49., 136., 14.], 19.);
            s.belfry(BRICK, [19., -48., 6., 6.], 0., 29.);
            s.belfry(BRICK, [-19., -48., 6., 6.], 0., 29.);
            s.statue(DARK, [0., 0., 7., 8.], 0., 9.);
        }
        "puerta-de-alcala" => {
            s.gate(SAND, [0., 0., 11., 7.], 0., 19.);
            s.gate(SAND, [10., 0., 9., 7.], 0., 16.);
            s.gate(SAND, [-10., 0., 9., 7.], 0., 16.);
            s.gate(SAND, [18., 0., 7., 7.], 0., 13.);
            s.gate(SAND, [-18., 0., 7., 7.], 0., 13.);
        }
        "royal-palace-of-madrid" => {
            s.masonry(PALE, [55., 0., 31., 137.], 0., 33.);
            s.masonry(PALE, [-55., 0., 31., 137.], 0., 33.);
            s.masonry(SAND, [0., 54., 111., 28.], 0., 32.5);
            s.masonry(SAND, [0., -54., 111., 28.], 0., 32.5);
            s.masonry(PALE, [58., 58., 24., 25.], 0., 39.);
            s.masonry(PALE, [-58., 58., 24., 25.], 0., 39.);
            s.portico(PALE, [0., 68., 39., 7.], 0., 35.);
        }
        "teatro-real" => {
            s.masonry(SAND, [0., 0., 81., 72.], 0., 31.);
            s.portico(PALE, [0., 39., 41., 12.], 0., 29.);
            s.pitched(PALE, [0., -11., 46., 39.], 46.);
        }
        "temple-of-debod" => {
            s.pool(WATER, [0., 0., 73., 39.], 0., 1.);
            s.masonry(SAND, [-13., 0., 22., 15.], 0., 11.);
            s.gate(SAND, [10., 0., 7., 3.], 0., 9.);
            s.gate(SAND, [24., 0., 6., 3.], 0., 8.);
        }
        _ => return None,
    }
    Some(())
}
