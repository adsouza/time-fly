use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "bourbon-street" => {
            s.pitched(BRICK, [0., 13., 97., 14.], 13.);
            s.pitched(ROSE, [0., -13., 91., 13.], 11.);
            s.block(TILE, [0., 5., 92., 4.], 7., 8.);
            s.block(COPPER, [0., -5., 88., 4.], 5., 6.);
        }
        "cafe-du-monde" => {
            s.pitched(PALE, [0., 0., 23., 13.], 8.);
            s.block(COPPER, [0., 11., 32., 12.], 4., 5.);
            s.block(WHITE, [14., 15., 1., 1.], 0., 4.);
            s.block(WHITE, [-14., 15., 1., 1.], 0., 4.);
        }
        "galatoires" => {
            s.masonry(PALE, [0., 0., 13., 23.], 0., 12.);
            s.masonry(WHITE, [0., 12., 14., 4.], 0., 7.);
            s.block(COPPER, [0., 14., 15., 4.], 4., 5.);
        }
        "labranche-house" => {
            s.pitched(ROSE, [0., 0., 28., 15.], 15.);
            s.block(TILE, [0., 8., 31., 4.], 5., 6.);
            s.block(TILE, [0., 8., 31., 4.], 9., 10.);
            s.block(TILE, [14., 9., 1., 1.], 0., 12.);
            s.block(TILE, [-14., 9., 1., 1.], 0., 12.);
        }
        "lafittes-blacksmith-shop" => {
            s.pitched(SAND, [0., 0., 19., 11.], 8.);
            s.block(BRICK, [5., 0., 2., 2.], 0., 10.);
            s.block(BRICK, [-5., 0., 2., 2.], 0., 10.);
            s.block(COPPER, [0., 6., 16., 2.], 3., 4.);
        }
        "musical-legends-park" => {
            s.lawn(GRASS, [0., 0., 19., 33.], 0., 1.);
            s.statue(GOLD, [4., 6., 2., 2.], 1., 3.);
            s.statue(GOLD, [-4., 6., 2., 2.], 1., 3.);
            s.statue(DARK, [0., -4., 2., 2.], 1., 3.);
            s.pitched(SAND, [0., -14., 17., 7.], 7.);
        }
        "old-absinthe-house" => {
            s.pitched(ROSE, [0., 0., 19., 15.], 11.);
            s.block(DARK, [0., 8., 21., 5.], 5., 6.);
            s.gate(PALE, [6., 7., 4., 3.], 0., 5.);
            s.gate(PALE, [-6., 7., 4., 3.], 0., 5.);
        }
        "preservation-hall" => {
            s.masonry(SAND, [0., 0., 10., 21.], 0., 9.);
            s.block(TILE, [0., 11., 11., 3.], 4., 5.);
            s.block(COPPER, [3., 11., 2., 1.], 0., 4.);
            s.block(COPPER, [-3., 11., 2., 1.], 0., 4.);
        }
        "royal-sonesta" => {
            s.masonry(BRICK, [0., 0., 64., 40.], 0., 23.);
            s.masonry(PALE, [22., 11., 18., 15.], 0., 25.);
            s.masonry(PALE, [-22., 11., 18., 15.], 0., 25.);
            s.block(TILE, [0., 20., 65., 5.], 6., 7.);
            s.block(TILE, [0., 20., 65., 5.], 11., 12.);
        }
        "st-louis-cathedral" => {
            s.nave(WHITE, [0., 0., 31., 54.], 26.);
            s.belfry(WHITE, [11., 23., 7., 7.], 0., 41.);
            s.belfry(WHITE, [-11., 23., 7., 7.], 0., 41.);
            s.belfry(WHITE, [0., 24., 9., 9.], 0., 56.);
            s.gate(PALE, [0., 27., 18., 7.], 0., 15.);
        }
        "steamboat-natchez" => {
            s.oval(WHITE, [0., 0., 80., 14.], 0., 4.);
            s.masonry(WHITE, [0., 0., 59., 13.], 0., 11.);
            s.drum(TILE, [4., 0., 2., 2.], 11., 22.);
            s.drum(TILE, [-4., 0., 2., 2.], 11., 22.);
            s.oval(RED, [-37., 0., 9., 12.], 0., 8.);
        }
        _ => return None,
    }
    Some(())
}
