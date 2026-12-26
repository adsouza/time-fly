use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "cathedral-of-our-lady-immaculate" => {
            s.nave(WHITE, [0., 0., 33., 72.], 26.);
            s.belfry(PALE, [11., 30., 7., 7.], 0., 32.);
            s.belfry(PALE, [-11., 30., 7., 7.], 0., 32.);
            s.rotunda(TILE, [0., -12., 14., 14.], 25., 39.);
            s.gate(WHITE, [0., 36., 14., 6.], 0., 18.);
        }
        "fairmont-monte-carlo" => {
            s.masonry(WHITE, [0., 0., 118., 42.], 0., 29.);
            s.masonry(PALE, [0., -8., 109., 37.], 29., 39.);
            s.pool(WATER, [21., -9., 26., 13.], 39., 40.);
        }
        "hotel-de-paris" => {
            s.pitched(SAND, [0., 0., 65., 47.], 27.);
            s.tower(SAND, [24., 16., 13., 13.], 0., 22.);
            s.tower(SAND, [-24., 16., 13., 13.], 0., 22.);
            s.rotunda(METAL, [24., 16., 13., 13.], 22., 36.);
            s.rotunda(METAL, [-24., 16., 13., 13.], 22., 36.);
            s.drum(PALE, [0., 19., 23., 21.], 0., 24.);
        }
        "la-rascasse" => {
            s.masonry(WHITE, [0., 0., 24., 16.], 0., 9.);
            s.drum(GLASS, [-8., 5., 17., 14.], 0., 8.);
            s.block(RED, [0., 8., 27., 5.], 4., 5.);
        }
        "monte-carlo-casino" => {
            s.pitched(SAND, [0., 0., 86., 41.], 25.);
            s.belfry(PALE, [17., 15.4, 11., 11.], 0., 36.);
            s.belfry(PALE, [-17., 15.4, 11., 11.], 0., 36.);
            s.rotunda(COPPER, [0., -4., 21., 21.], 21., 37.);
            s.portico(PALE, [0., 22., 26., 7.], 0., 20.);
        }
        "oceanographic-museum-of-monaco" => {
            s.masonry(PALE, [0., 0., 97., 28.], 0., 41.);
            s.masonry(SAND, [38., 0., 22., 35.], 0., 46.);
            s.masonry(SAND, [-38., 0., 22., 35.], 0., 46.);
            s.portico(WHITE, [0., 15., 29., 8.], 0., 40.);
        }
        "port-hercules" => {
            s.span(SAND, [0., 0., 135., 13.], 0., 4.);
            s.oval(WHITE, [29., 17., 50., 14.], 0., 9.);
            s.oval(WHITE, [-29., 17., 50., 14.], 0., 9.);
            s.masonry(WHITE, [26., 17., 30., 11.], 9., 15.);
            s.masonry(WHITE, [-26., 17., 30., 11.], 9., 15.);
        }
        "rainier-iii-nautical-stadium" => {
            s.block(STONE, [0., 0., 76., 44.], 0., 4.);
            s.block(WATER, [0., 0., 50., 25.], 4., 4.2);
            s.belfry(WHITE, [29., 0., 4., 4.], 4., 14.);
        }
        "sainte-devote-chapel" => {
            s.pitched(PALE, [0., 0., 13., 26.], 14.);
            s.belfry(PALE, [-5., 9., 5., 5.], 0., 24.);
            s.gate(WHITE, [0., 13., 6., 3.], 0., 9.);
        }
        "yacht-club-de-monaco" => {
            s.drum(WHITE, [0., 0., 121., 28.], 0., 17.);
            s.drum(GLASS, [9., 0., 95., 24.], 17., 26.);
            s.block(METAL, [0., 0., 133., 32.], 17., 19.);
            s.needle(METAL, [34., 0., 1., 2.], 19., 41.);
            s.needle(METAL, [-34., 0., 1., 2.], 19., 41.);
        }
        _ => return None,
    }
    Some(())
}
