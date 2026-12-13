use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "botanical-building" => {
            s.barrel(BRICK, [25., 0., 17., 38.], 3., 13.);
            s.barrel(BRICK, [-25., 0., 17., 38.], 3., 13.);
            s.rotunda(BRICK, [0., 0., 22., 22.], 0., 21.);
            s.masonry(SAND, [25., 0., 16., 34.], 0., 5.);
            s.masonry(SAND, [-25., 0., 16., 34.], 0., 5.);
            s.pool(WATER, [0., 49., 18., 56.], 0., 1.);
        }
        "gaslamp-quarter" => {
            s.pitched(BRICK, [18., 0., 18., 82.], 17.);
            s.pitched(BRICK, [-18., 0., 18., 82.], 17.);
            s.dial(SAND, [13., 36., 7., 7.], 0., 25.);
            s.masonry(ROSE, [-18., -24., 19., 25.], 0., 21.);
        }
        "maritime-museum-of-san-diego" => {
            s.oval(TILE, [0., 0., 82., 12.], 0., 6.);
            s.needle(SAND, [21., 0., 2., 3.], 6., 41.);
            s.needle(SAND, [-21., 0., 2., 3.], 6., 41.);
            s.needle(SAND, [0., 0., 2., 3.], 6., 47.);
            s.sail(WHITE, [21., 0., 18., 7.], 11., 35.);
            s.sail(WHITE, [-21., 0., 18., 7.], 11., 35.);
        }
        "mission-basilica-san-diego-de-alcala" => {
            s.pitched(SAND, [0., 0., 13., 42.], 12.);
            s.gate(WHITE, [11., 20., 4., 3.], 0., 12.);
            s.gate(WHITE, [-11., 20., 4., 3.], 0., 12.);
            s.gate(WHITE, [11., 20., 5., 4.], 0., 16.);
            s.pitched(SAND, [-18., -16., 31., 8.], 8.);
        }
        "mt-soledad-national-veterans-memorial" => {
            s.ring(SAND, Vec2::new(0., 0.), [11., 14.], 0., 2.);
            s.block(WHITE, [0., 0., 2., 2.], 0., 13.);
            s.block(WHITE, [0., 0., 8., 2.], 8., 10.);
        }
        "museum-of-us" => {
            s.pitched(SAND, [0., 0., 62., 28.], 18.);
            s.rotunda(BLUE, [0., 0., 24., 24.], 14., 34.);
            s.dial(PALE, [24., 9., 10., 10.], 0., 61.);
            s.gate(SAND, [0., 14., 12., 4.], 0., 21.);
        }
        _ => return None,
    }
    Some(())
}
