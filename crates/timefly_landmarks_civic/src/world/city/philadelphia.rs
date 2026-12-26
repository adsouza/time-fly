use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "boathouse-row" => {
            s.pitched(WHITE, [10., 0., 16., 18.], 12.);
            s.pitched(WHITE, [-10., 0., 16., 18.], 12.);
            s.pitched(SAND, [29., 1., 19., 17.], 14.);
            s.pitched(SAND, [-29., 1., 19., 17.], 14.);
            s.pitched(BRICK, [48., 0., 17., 19.], 11.);
            s.pitched(BRICK, [-48., 0., 17., 19.], 11.);
            s.belfry(BRICK, [32., 6., 4., 4.], 0., 19.);
        }
        "elfreths-alley-museum" => {
            s.pitched(BRICK, [1., 9., 52., 10.], 11.);
            s.pitched(BRICK, [1., -9., 52., 10.], 12.);
            s.pitched(ROSE, [14., 8., 9., 13.], 14.);
        }
        "fisher-fine-arts-library" => {
            s.pitched(BRICK, [0., 0., 27., 46.], 23.);
            s.belfry(BRICK, [-10., 16., 9., 9.], 0., 35.);
            s.gate(RED, [0., 23., 9., 5.], 0., 14.);
        }
        "frankford-avenue-bridge" => {
            s.arcades(SAND, [0., 0., 47., 13.], 0., 7., 3);
        }
        "franklin-institute" => {
            s.masonry(PALE, [0., 0., 74., 71.], 0., 22.);
            s.portico(WHITE, [0., 38., 42., 14.], 0., 25.);
            s.rotunda(METAL, [16., -12., 25., 25.], 21., 36.);
        }
        "genos-steaks" => {
            s.masonry(RED, [0., 0., 16., 20.], 0., 6.);
            s.block(GOLD, [0., 11., 18., 4.], 3., 4.);
            s.block(ROSE, [2., 9., 9., 2.], 6., 10.);
        }
        "independence-hall" => {
            s.pitched(BRICK, [0., 0., 32., 20.], 18.);
            s.pitched(BRICK, [27., 0., 18., 14.], 11.);
            s.pitched(BRICK, [-27., 0., 18., 14.], 11.);
            s.dial(WHITE, [0., 8., 8., 8.], 0., 42.);
            s.shard(TILE, [0., 8., 5., 5.], 40., 51.);
        }
        "john-f-kennedy-plaza-love-park" => {
            s.pool(WATER, [0., 0., 42., 32.], 0., 1.);
            s.love();
            s.drum(GLASS, [29., -19., 16., 16.], 0., 8.);
        }
        "liberty-bell-center" => {
            s.curtain(GLASS, [0., 0., 20., 72.], 0., 9.);
            s.masonry(BRICK, [-7., 0., 9., 67.], 0., 11.);
            s.rotunda(GOLD, [5., 35., 4., 4.], 0., 4.);
        }
        "one-liberty-place" => {
            s.curtain(GLASS, [0., 0., 51., 52.], 0., 198.);
            s.curtain(GLASS, [0., 0., 39., 41.], 198., 232.);
            s.shard(METAL, [0., 0., 41., 43.], 232., 258.);
            s.shard(METAL, [0., 0., 2., 2.], 255., 288.);
        }
        "pats-king-of-steaks" => {
            s.masonry(WHITE, [0., 0., 19., 14.], 0., 5.);
            s.block(RED, [0., 8., 23., 6.], 3., 4.);
            s.block(RED, [0., 6., 15., 1.], 5., 7.);
        }
        "philadelphia-city-hall" => {
            s.masonry(PALE, [47., 0., 27., 117.], 0., 38.);
            s.masonry(PALE, [-47., 0., 27., 117.], 0., 38.);
            s.masonry(PALE, [0., 46., 99., 26.], 0., 41.);
            s.masonry(PALE, [0., -46., 99., 26.], 0., 41.);
            s.dial(PALE, [0., -46., 25., 24.], 41., 155.);
            s.statue(DARK, [0., -46., 6., 6.], 155., 167.);
        }
        "philadelphia-museum-of-art" => {
            s.pitched(SAND, [0., 0., 112., 54.], 29.);
            s.pitched(SAND, [66., 17., 35., 93.], 27.);
            s.pitched(SAND, [-66., 17., 35., 93.], 27.);
            s.portico(PALE, [0., 32., 54., 15.], 0., 29.);
            s.stairs([0., 59., 74., 41.], 0., 7.);
        }
        "xfinity-mobile-arena" => {
            s.arena(STONE, [0., 0., 149., 189.], 0., 37.);
            s.masonry(BRICK, [0., 83., 112., 19.], 0., 24.);
            s.curtain(GLASS, [57., 66., 21., 21.], 0., 30.);
            s.curtain(GLASS, [-57., 66., 21., 21.], 0., 30.);
        }
        _ => return None,
    }
    Some(())
}
