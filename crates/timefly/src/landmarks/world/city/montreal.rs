use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "apple-sainte-catherine" => {
            s.curtain(GLASS, [0., 0., 23., 37.], 0., 12.);
            s.block(METAL, [12., 0., 2., 39.], 0., 14.);
            s.block(METAL, [-12., 0., 2., 39.], 0., 14.);
            s.block(METAL, [0., 0., 26., 39.], 12., 14.);
        }
        "basilique-notre-dame-de-montreal" => {
            s.nave(STONE, [0., 0., 46., 79.], 34.);
            s.masonry(PALE, [17., 34., 11., 11.], 0., 60.);
            s.masonry(PALE, [-17., 34., 11., 11.], 0., 60.);
            s.gate(SAND, [0., 39., 22., 5.], 0., 25.);
        }
        "biodome-de-montreal" => {
            s.oval(PALE, [0., 0., 144., 97.], 0., 12.);
            s.vault(WHITE, [0., 0., 147., 96.], 12., 33.);
            s.sail(WHITE, [6., -8., 103., 91.], 12., 45.);
        }
        "biosphere" => {
            s.globe(GLASS, [0., 0., 76., 76.], 1., 62.);
            s.masonry(PALE, [0., 0., 31., 25.], 0., 18.);
        }
        "casino-montreal" => {
            s.drum(WHITE, [0., 0., 79., 74.], 0., 29.);
            s.drum(METAL, [4., -9., 56., 58.], 29., 43.);
            s.drum(WHITE, [-1., -14., 47., 54.], 43., 52.);
            s.barrel(GLASS, [24., 29., 16., 61.], 15., 35.);
        }
        "centre-bell" => {
            s.masonry(BRICK, [0., 0., 133., 169.], 0., 32.);
            s.vault(METAL, [0., 0., 131., 167.], 32., 39.);
            s.curtain(GLASS, [0., 77., 98., 17.], 0., 23.);
        }
        "cinema-du-musee" => {
            s.masonry(SAND, [0., 0., 26., 19.], 0., 10.);
            s.curtain(GLASS, [0., 10., 21., 3.], 0., 6.);
            s.block(RED, [0., 11., 16., 2.], 6., 7.);
        }
        "congregation-shaar-hashomayim" => {
            s.pitched(SAND, [0., 0., 39., 56.], 22.);
            s.portico(PALE, [0., 27., 25., 9.], 0., 23.);
            s.masonry(PALE, [15., 24., 7., 8.], 0., 29.);
            s.masonry(PALE, [-15., 24., 7., 8.], 0., 29.);
        }
        "gibeau-orange-julep" => {
            s.oval(ROSE, [0., 0., 22., 22.], 0., 5.);
            s.globe(GOLD, [0., 0., 21., 21.], 1., 18.);
            s.block(RED, [0., 11., 17., 2.], 4., 5.);
        }
        "grande-roue-de-montreal" => {
            s.wheel(WHITE, [0., 0., 57., 22.], 0., 60.);
            s.oval(STONE, [0., 0., 37., 23.], 0., 3.);
        }
        "montreal-clock-tower" => {
            s.dial(WHITE, [0., 0., 7., 7.], 0., 45.);
            s.masonry(PALE, [8., 0., 13., 5.], 0., 8.);
            s.shard(WHITE, [16., 0., 4., 4.], 0., 14.);
        }
        "montreal-museum-of-fine-arts" => {
            s.masonry(WHITE, [0., 0., 42., 31.], 0., 17.);
            s.portico(PALE, [0., 17., 26., 6.], 0., 18.);
            s.curtain(GLASS, [-24., 0., 14., 33.], 0., 21.);
        }
        "mount-royal-chalet" => {
            s.pitched(SAND, [0., 0., 62., 27.], 19.);
            s.masonry(PALE, [26., 10., 12., 11.], 0., 13.);
            s.masonry(PALE, [-26., 10., 12., 11.], 0., 13.);
            s.block(BRICK, [21., -4., 3., 3.], 0., 22.);
            s.block(BRICK, [-21., -4., 3., 3.], 0., 22.);
        }
        "percival-molson-memorial-stadium" => {
            s.field(SAND, [0., 0., 131., 185.], 0., 14.);
            s.masonry(BRICK, [-57., 0., 19., 124.], 10., 23.);
            s.block(WHITE, [56., 0., 13., 115.], 13., 20.);
        }
        "place-des-arts" => {
            s.drum(PALE, [0., 0., 63., 56.], 0., 28.);
            s.masonry(SAND, [0., -44., 103., 41.], 0., 25.);
            s.lean(GLASS, [43., 7., 38., 31.], 0., 22.);
        }
        "stade-olympique" => {
            s.arena(WHITE, [0., 0., 183., 232.], 0., 49.);
            s.lean(WHITE, [33., -105., 81., 37.], 0., 165.);
            s.blades();
        }
        "stade-saputo" => {
            s.field(BLUE, [0., 0., 139., 171.], 0., 18.);
            s.block(WHITE, [56., 0., 26., 133.], 17., 24.);
            s.masonry(WHITE, [56., 55., 13., 31.], 0., 20.);
            s.masonry(WHITE, [-56., 55., 13., 31.], 0., 20.);
        }
        _ => return None,
    }
    Some(())
}
