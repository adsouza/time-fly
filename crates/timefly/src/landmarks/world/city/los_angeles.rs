use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "ahmanson-theatre-mark-taper-forum" => {
            s.masonry(PALE, [0., -27., 63., 56.], 0., 29.);
            s.block(TILE, [0., -34., 42., 22.], 0., 39.);
            s.drum(WHITE, [0., 27., 46., 46.], 0., 14.);
            s.oval(PALE, [0., 27., 50., 50.], 14., 16.);
        }
        "apple-tower-theatre" => {
            s.masonry(PALE, [0., 0., 25., 54.], 0., 18.);
            s.dial(STONE, [-9., 23., 6., 6.], 0., 33.);
            s.gate(WHITE, [0., 28., 12., 3.], 0., 15.);
        }
        "bmo-stadium" => {
            s.field(DARK, [0., 0., 162., 205.], 0., 28.);
            s.block(WHITE, [63., 0., 35., 164.], 28., 33.);
            s.block(WHITE, [-63., 0., 35., 164.], 28., 33.);
            s.block(METAL, [0., -82., 117., 28.], 27., 38.);
        }
        "capitol-records" => {
            s.masonry(PALE, [0., 0., 49., 32.], 0., 7.);
            s.drum(WHITE, [0., 0., 30., 30.], 7., 46.);
            s.oval(WHITE, [0., 0., 35., 35.], 46., 47.);
            s.shard(METAL, [0., 0., 2., 2.], 47., 67.);
        }
        "cathedral-of-our-lady-of-the-angels" => {
            s.masonry(SAND, [0., 0., 57., 82.], 0., 27.);
            s.lean(PALE, [-19., -6., 25., 68.], 0., 37.);
            s.curtain(GOLD, [8., 42., 24., 5.], 0., 29.);
            s.masonry(SAND, [43., 34., 9., 10.], 0., 47.);
        }
        "crypto-com-arena" => {
            s.arena(METAL, [0., 0., 146., 180.], 0., 41.);
            s.curtain(GLASS, [0., 78., 96., 24.], 0., 24.);
            s.block(RED, [0., 90., 90., 2.], 25., 28.);
        }
        "dignity-health-sports-park" => {
            s.field(WHITE, [0., 0., 162., 212.], 0., 22.);
            s.barrel(WHITE, [65., 0., 35., 166.], 22., 35.);
            s.barrel(WHITE, [-65., 0., 35., 166.], 22., 35.);
        }
        "getty-center" => {
            s.masonry(PALE, [43., 10., 53., 64.], 0., 19.);
            s.masonry(PALE, [-43., 10., 53., 64.], 0., 19.);
            s.drum(WHITE, [0., -33., 44., 44.], 0., 27.);
            s.masonry(WHITE, [0., 50., 107., 22.], 0., 14.);
            s.lawn(GRASS, [0., 15., 22., 47.], 0., 1.);
        }
        "getty-villa" => {
            s.pitched(SAND, [24., 0., 13., 99.], 12.);
            s.pitched(SAND, [-24., 0., 13., 99.], 12.);
            s.pitched(SAND, [0., -45., 63., 22.], 16.);
            s.pool(WATER, [0., 0., 16., 72.], 0., 1.);
            s.portico(PALE, [0., -30., 29., 9.], 0., 11.);
        }
        "griffith-observatory" => {
            s.masonry(PALE, [0., 0., 86., 31.], 0., 12.);
            s.rotunda(TILE, [0., 0., 31., 31.], 12., 34.);
            s.rotunda(TILE, [33., 0., 18., 18.], 12., 22.);
            s.rotunda(TILE, [-33., 0., 18., 18.], 12., 22.);
            s.portico(PALE, [0., 19., 22., 9.], 0., 14.);
        }
        "hollywood-bowl" => {
            s.oval(STONE, [0., 0., 82., 45.], 0., 3.);
            s.barrel(WHITE, [0., -10., 55., 20.], 3., 28.);
            s.barrel(PALE, [0., -6., 45., 20.], 3., 24.);
            s.barrel(DARK, [0., -7., 36., 9.], 3., 19.);
        }
        "hollywood-sign" => {
            s.hollywood();
        }
        "intuit-dome" => {
            s.arena(TILE, [0., 0., 170., 177.], 0., 38.);
            s.vault(METAL, [0., 0., 176., 182.], 31., 48.);
            s.curtain(GLASS, [36., 75., 70., 22.], 0., 22.);
        }
        "kia-forum" => {
            s.drum(RED, [0., 0., 123., 123.], 0., 23.);
            s.vault(WHITE, [0., 0., 126., 126.], 23., 31.);
            s.forum();
        }
        "la-brea-tar-pits-museum" => {
            s.pool(DARK, [0., 0., 65., 45.], 0., 1.);
            s.masonry(BRICK, [-12., -44., 51., 38.], 0., 11.);
            s.shard(METAL, [-8., -43., 23., 23.], 11., 18.);
        }
        "los-angeles-city-hall" => {
            s.masonry(PALE, [0., 0., 92., 63.], 0., 31.);
            s.setback(WHITE, [0., 0., 55., 45.], 31., 122.);
            s.shard(PALE, [0., 0., 22., 20.], 122., 138.);
        }
        _ => return None,
    }
    Some(())
}
