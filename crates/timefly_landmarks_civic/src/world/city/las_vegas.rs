use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "bellagio" => {
            s.masonry(SAND, [0., 0., 138., 26.], 0., 106.);
            s.masonry(PALE, [54., 27., 29., 86.], 0., 101.);
            s.masonry(PALE, [-54., 27., 29., 86.], 0., 101.);
            s.rotunda(COPPER, [0., 0., 25., 25.], 100., 117.);
            s.pool(WATER, [0., 119., 151., 76.], 0., 1.);
        }
        "caesars-palace" => {
            s.masonry(PALE, [0., 0., 123., 32.], 0., 90.);
            s.masonry(WHITE, [51., 28., 36., 85.], 0., 111.);
            s.masonry(WHITE, [-51., 28., 36., 85.], 0., 111.);
            s.portico(WHITE, [0., 71., 63., 23.], 0., 28.);
            s.rotunda(GOLD, [0., 43., 36., 36.], 0., 39.);
        }
        "circus-circus" => {
            s.masonry(WHITE, [0., 0., 132., 27.], 0., 71.);
            s.oval(RED, [0., 48., 77., 77.], 0., 15.);
            s.shard(WHITE, [0., 48., 87., 87.], 15., 38.);
            s.shard(RED, [0., 48., 12., 12.], 34., 48.);
        }
        "excalibur-hotel-casino" => {
            s.masonry(WHITE, [0., 0., 164., 31.], 0., 73.);
            s.belfry(RED, [48., 43., 14., 14.], 0., 53.);
            s.belfry(RED, [-48., 43., 14., 14.], 0., 53.);
            s.shard(BLUE, [48., 43., 19., 19.], 44., 62.);
            s.shard(BLUE, [-48., 43., 19., 19.], 44., 62.);
            s.gate(SAND, [0., 49., 47., 14.], 0., 29.);
            s.belfry(PALE, [25., 49., 16., 16.], 0., 48.);
            s.belfry(PALE, [-25., 49., 16., 16.], 0., 48.);
        }
        "flamingo-las-vegas" => {
            s.masonry(WHITE, [0., 0., 142., 26.], 0., 80.);
            s.masonry(ROSE, [-43., 23., 33., 95.], 0., 76.);
            s.block(ROSE, [45., 37., 27., 11.], 0., 43.);
            s.block(GOLD, [45., 42., 29., 6.], 24., 34.);
        }
        "fontainebleau-las-vegas" => {
            s.drum(BLUE, [0., 0., 156., 45.], 0., 224.);
            s.curtain(GLASS, [29., 36., 95., 57.], 0., 31.);
            s.block(WHITE, [0., 0., 131., 29.], 224., 228.);
        }
        "formula-1-pit-building" => {
            s.curtain(DARK, [0., 0., 267., 34.], 0., 21.);
            s.block(RED, [0., 0., 283., 39.], 21., 24.);
            s.block(TILE, [-54., 0., 119., 24.], 24., 28.);
        }
        "hard-rock-hotel-casino" => {
            s.masonry(WHITE, [0., 0., 141., 29.], 0., 93.);
            s.oval(GLASS, [0., 62., 54., 25.], 0., 47.);
            s.oval(GLASS, [0., 62., 36., 25.], 44., 75.);
            s.truss(GOLD, [35., 52., 7., 7.], 0., 119.);
        }
        "high-roller-wheel" => {
            s.wheel(METAL, [0., 0., 158., 47.], 0., 168.);
            s.masonry(WHITE, [0., 22., 41., 21.], 0., 13.);
        }
        "little-church-of-the-west" => {
            s.pitched(BRICK, [0., 0., 8., 23.], 9.);
            s.belfry(SAND, [0., 10., 4., 4.], 0., 15.);
            s.gate(WHITE, [0., 13., 4., 2.], 0., 5.);
        }
        "luxor" => {
            s.shard(DARK, [0., 0., 183., 183.], 0., 107.);
            s.column(SAND, [104., 0., 8., 8.], 0., 43.);
            s.statue(SAND, [0., 113., 17., 23.], 0., 29.);
        }
        "mandalay-bay" => {
            s.curtain(GOLD, [0., 0., 154., 28.], 0., 146.);
            s.curtain(GOLD, [0., 27., 34., 109.], 0., 139.);
            s.drum(GLASS, [0., 0., 36., 33.], 0., 148.);
        }
        "mgm-grand" => {
            s.curtain(COPPER, [0., 0., 179., 39.], 0., 89.);
            s.curtain(COPPER, [0., 0., 42., 161.], 0., 88.);
            s.drum(GOLD, [34., 77., 31., 32.], 0., 24.);
            s.statue(GOLD, [64., 82., 11., 10.], 0., 16.);
        }
        "new-york-new-york-hotel-casino" => {
            s.setback(PALE, [-37., 0., 35., 41.], 0., 161.);
            s.setback(BRICK, [0., 13., 42., 42.], 0., 115.);
            s.setback(SAND, [34., -7., 29., 33.], 0., 126.);
            s.statue(COPPER, [-26., 57., 14., 12.], 0., 46.);
        }
        "paris-las-vegas-hotel-casino" => {
            s.masonry(PALE, [0., 0., 137., 27.], 0., 111.);
            s.truss(SAND, [0., 56., 62., 62.], 0., 165.);
            s.block(SAND, [0., 56., 38., 33.], 45., 49.);
            s.block(SAND, [0., 56., 25., 25.], 81., 84.);
            s.gate(SAND, [56., 42., 25., 12.], 0., 32.);
            s.taper(GOLD, [-54., 59., 9., 9.], 0., 24., [3., 3.]);
            s.globe(BLUE, [-54., 59., 24., 24.], 23., 47.);
        }
        "resorts-world-las-vegas" => {
            s.curtain(RED, [0., 0., 171., 33.], 0., 205.);
            s.curtain(RED, [-73., -33., 95., 34.], 0., 177.);
            s.block(DARK, [21., 17., 97., 2.], 47., 168.);
        }
        "rio-hotel-casino-a-destination-by-hyatt-hotel" => {
            s.curtain(BLUE, [0., 0., 124., 33.], 0., 108.);
            s.curtain(RED, [37., -12., 36., 81.], 0., 123.);
            s.block(ROSE, [0., 0., 124., 35.], 89., 94.);
        }
        "sphere" => {
            s.globe(DARK, [0., 0., 157., 157.], 1., 112.);
            s.oval(TILE, [0., 0., 120., 120.], 0., 13.);
        }
        "strat-hotel-casino-tower" => {
            s.needle(WHITE, [0., 0., 19., 43.], 0., 350.);
            s.masonry(PALE, [66., -19., 94., 31.], 0., 72.);
            s.shard(RED, [4., 0., 5., 5.], 286., 341.);
            s.shard(RED, [-4., 0., 5., 5.], 286., 341.);
        }
        "t-mobile-arena" => {
            s.arena(BRICK, [0., 0., 141., 171.], 0., 39.);
            s.drum(GLASS, [19., 66., 92., 41.], 0., 28.);
            s.block(METAL, [24., 81., 73., 10.], 21., 26.);
        }
        "treasure-island-las-vegas" => {
            s.masonry(SAND, [0., 0., 145., 32.], 0., 100.);
            s.masonry(PALE, [0., 0., 32., 96.], 0., 96.);
            s.pool(WATER, [0., 72., 93., 42.], 0., 1.);
            s.oval(BRICK, [0., 72., 43., 9.], 0., 6.);
            s.needle(BRICK, [0., 72., 1., 2.], 6., 23.);
        }
        "welcome-to-fabulous-las-vegas-sign" => {
            s.block(BLUE, [1.8, 0., 0.4, 0.4], 0., 6.);
            s.block(BLUE, [-1.8, 0., 0.4, 0.4], 0., 6.);
            s.oval(WHITE, [0., 0., 6., 1.], 3., 6.);
            s.block(RED, [0., 0.2, 4., 1.], 4., 5.);
            s.shard(GOLD, [0., 0., 2., 1.], 6., 8.);
        }
        "wynn-las-vegas" => {
            s.drum(BRICK, [0., 0., 174., 36.], 0., 187.);
            s.drum(GOLD, [0., 0., 176., 37.], 181., 184.);
            s.masonry(SAND, [0., 51., 154., 71.], 0., 22.);
        }
        _ => return None,
    }
    Some(())
}
