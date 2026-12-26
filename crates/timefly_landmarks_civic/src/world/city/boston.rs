use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "200-clarendon-street" => {
            s.curtain(GLASS, [0., 0., 92., 32.], 0., 241.);
            s.block(TILE, [22., 0., 5., 33.], 0., 240.);
        }
        "boston-city-hall" => {
            s.masonry(BRICK, [0., 0., 84., 68.], 0., 11.);
            s.masonry(STONE, [0., 0., 57., 55.], 11., 23.);
            s.masonry(STONE, [0., 0., 93., 76.], 23., 38.);
            s.block(STONE, [32., 2., 9., 51.], 9., 23.);
            s.block(STONE, [-32., 2., 9., 51.], 9., 23.);
        }
        "boston-public-library" => {
            s.masonry(SAND, [34., 0., 19., 69.], 0., 23.);
            s.masonry(SAND, [-34., 0., 19., 69.], 0., 23.);
            s.masonry(PALE, [0., 25., 86., 22.], 0., 24.);
            s.masonry(PALE, [0., -25., 86., 18.], 0., 24.);
            s.gate(PALE, [0., 37., 23., 6.], 0., 18.);
        }
        "bunker-hill-monument" => {
            s.obelisk();
        }
        "faneuil-hall-marketplace" => {
            s.pitched(BRICK, [0., 0., 44., 23.], 18.);
            s.rotunda(WHITE, [0., 0., 6., 6.], 18., 25.);
            s.dial(WHITE, [18., 0., 5., 5.], 0., 24.);
        }
        "fenway-park" => {
            s.ballpark(BRICK, [0., 0., 185., 174.], 0., 21.);
            // The Green Monster, the left field wall.
            let wall = [[-62., -16.], [-59., -18.], [-22., -57.], [-25., -59.]].map(Vec2::from);
            s.polygon(COPPER, &wall, 0., 12.);
            s.truss(TILE, [63., -57., 5., 5.], 0., 42.);
            s.truss(TILE, [-63., -57., 5., 5.], 0., 42.);
            s.masonry(BRICK, [0., 71., 87., 28.], 0., 32.);
        }
        "isabella-stewart-gardner-museum" => {
            s.pitched(SAND, [18., 0., 11., 52.], 19.);
            s.pitched(SAND, [-18., 0., 11., 52.], 19.);
            s.pitched(SAND, [0., 21., 42., 12.], 19.);
            s.pitched(SAND, [0., -21., 42., 12.], 19.);
            s.vault(GLASS, [0., 0., 25., 29.], 18., 23.);
        }
        "massachusetts-state-house" => {
            s.masonry(BRICK, [0., 0., 78., 31.], 0., 24.);
            s.portico(WHITE, [0., 18., 44., 9.], 0., 26.);
            s.rotunda(GOLD, [0., 0., 24., 24.], 24., 46.);
            s.masonry(PALE, [58., -6., 43., 41.], 0., 21.);
            s.masonry(PALE, [-58., -6., 43., 41.], 0., 21.);
        }
        "museum-of-fine-arts" => {
            s.masonry(SAND, [0., 0., 148., 56.], 0., 23.);
            s.portico(PALE, [0., 31., 51., 12.], 0., 25.);
            s.pitched(STONE, [55., -21., 39., 71.], 29.);
            s.pitched(STONE, [-55., -21., 39., 71.], 29.);
        }
        "old-north-church" => {
            s.pitched(BRICK, [0., 0., 18., 35.], 16.);
            s.belfry(WHITE, [0., 16., 6., 6.], 0., 53.);
            s.shard(WHITE, [0., 16., 6., 6.], 41., 58.);
        }
        "paul-revere-house" => {
            s.pitched(SAND, [0., 0., 13., 10.], 10.);
            s.block(BRICK, [-3., -1., 2., 2.], 0., 12.);
            s.block(BRICK, [4., -1., 2., 2.], 0., 12.);
        }
        "ray-and-maria-stata-center" => {
            s.lean(METAL, [-31., 0., 33., 41.], 0., 33.);
            s.lean(BRICK, [8., -9., 27., 34.], 0., 41.);
            s.drum(GOLD, [32., 8., 22., 24.], 0., 31.);
            s.sail(METAL, [-4., 22., 43., 37.], 0., 27.);
        }
        "south-station" => {
            s.masonry(SAND, [0., 0., 95., 39.], 0., 26.);
            s.drum(PALE, [39., 5., 41., 43.], 0., 29.);
            s.dial(SAND, [46., 21., 9., 9.], 23., 36.);
            s.barrel(METAL, [20., -75., 39., 115.], 4., 21.);
            s.barrel(METAL, [-20., -75., 39., 115.], 4., 21.);
        }
        "td-garden" => {
            s.masonry(SAND, [0., 0., 139., 152.], 0., 41.);
            s.barrel(WHITE, [0., 0., 127., 134.], 41., 48.);
            s.curtain(GLASS, [0., 74., 116., 13.], 0., 29.);
        }
        "trinity-church-boston" => {
            s.nave(SAND, [0., 0., 51., 67.], 27.);
            s.belfry(BRICK, [0., -9., 21., 21.], 0., 64.);
            s.belfry(SAND, [15., 26., 9., 9.], 0., 39.);
            s.belfry(SAND, [-15., 26., 9., 9.], 0., 39.);
            s.gate(RED, [0., 32., 19., 9.], 0., 17.);
        }
        "union-oyster-house" => {
            s.masonry(BRICK, [0., 0., 18., 22.], 0., 13.);
            s.masonry(BRICK, [-15., 0., 15., 22.], 0., 11.);
            s.block(RED, [0., 12., 19., 2.], 3., 5.);
        }
        _ => return None,
    }
    Some(())
}
