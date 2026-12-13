use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "belem-tower" => {
            s.masonry(SAND, [0., 0., 22., 27.], 0., 10.);
            s.masonry(PALE, [0., -6., 15., 14.], 0., 28.);
            s.rotunda(SAND, [6., -12., 4., 4.], 27., 33.);
            s.rotunda(SAND, [-6., -12., 4., 4.], 27., 33.);
            s.rotunda(PALE, [10., 11., 4., 4.], 9., 15.);
            s.rotunda(PALE, [-10., 11., 4., 4.], 9., 15.);
        }
        "carmo-convent" => {
            s.masonry(STONE, [9., 0., 3., 46.], 0., 14.);
            s.masonry(STONE, [-9., 0., 3., 46.], 0., 14.);
            s.gate(SAND, [0., 24., 21., 6.], 0., 21.);
            s.gate(SAND, [0., -21., 21., 4.], 0., 19.);
            s.gate(PALE, [0., 11., 18., 2.], 0., 16.);
            s.gate(PALE, [0., -6., 18., 2.], 0., 16.);
        }
        "castelo-de-sao-jorge" => {
            s.curtainwall();
            s.masonry(SAND, [42., 27., 14., 13.], 0., 25.);
            s.masonry(SAND, [-42., 27., 14., 13.], 0., 25.);
            s.masonry(STONE, [0., 28., 93., 5.], 0., 15.);
        }
        "cathedral-of-lisbon" => {
            s.nave(SAND, [0., 0., 39., 78.], 28.);
            s.masonry(STONE, [13., 31., 11., 11.], 0., 37.);
            s.masonry(STONE, [-13., 31., 11., 11.], 0., 37.);
            s.gate(SAND, [0., 39., 12., 6.], 0., 19.);
        }
        "elevador-de-santa-justa" => {
            s.masonry(TILE, [3., 0., 3., 7.], 0., 42.);
            s.masonry(TILE, [-3., 0., 3., 7.], 0., 42.);
            s.block(TILE, [0., 0., 12., 9.], 42., 45.);
            s.block(METAL, [0., -15., 24., 5.], 35., 37.);
        }
        "mosteiro-dos-jeronimos" => {
            s.pitched(SAND, [0., 0., 174., 40.], 21.);
            s.nave(PALE, [54., 0., 47., 87.], 36.);
            s.belfry(PALE, [36., 14., 12., 12.], 0., 48.);
            s.gate(SAND, [0., 20., 14., 9.], 0., 28.);
        }
        "national-palace-of-pena" => {
            s.masonry(GOLD, [0., 0., 62., 33.], 0., 20.);
            s.drum(RED, [-28., 5., 17., 17.], 0., 36.);
            s.dial(RED, [9., 7., 11., 11.], 0., 44.);
            s.rotunda(PALE, [23., -4., 19., 19.], 18., 34.);
            s.gate(SAND, [-7., 20., 17., 9.], 0., 18.);
        }
        _ => return None,
    }
    Some(())
}
