use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "amalienborg" => {
            s.pitched(PALE, [43., 44., 44., 21.], 22.);
            s.pitched(PALE, [-43., 44., 44., 21.], 22.);
            s.pitched(PALE, [43., -44., 44., 21.], 22.);
            s.pitched(PALE, [-43., -44., 44., 21.], 22.);
            s.statue(DARK, [0., 0., 6., 6.], 0., 12.);
        }
        "byfraktal-af-elisabeth-toubro" => {
            s.lean(COPPER, [0., 0., 3., 2.], 0., 4.);
            s.truss(COPPER, [1., 0., 2., 2.], 0., 7.);
            s.globe(COPPER, [-2., 0., 2., 2.], 2., 4.);
        }
        "christiansborg-palace" => {
            s.pitched(STONE, [50., 0., 32., 104.], 28.);
            s.pitched(STONE, [-50., 0., 32., 104.], 28.);
            s.pitched(SAND, [0., 41., 122., 33.], 35.);
            s.dial(STONE, [0., 41., 18., 18.], 0., 91.);
            s.needle(COPPER, [0., 41., 4., 6.], 91., 106.);
        }
        "circle-bridge" => {
            s.circles();
        }
        "copenhagen-city-hall" => {
            s.pitched(BRICK, [0., 0., 88., 41.], 29.);
            s.dial(BRICK, [36., 14., 12., 12.], 0., 105.);
            s.belfry(RED, [21., 18., 7., 7.], 0., 38.);
            s.belfry(RED, [-21., 18., 7., 7.], 0., 38.);
            s.gate(SAND, [0., 21., 18., 5.], 0., 22.);
        }
        "copenhill" => {
            s.masonry(METAL, [0., 0., 66., 161.], 0., 37.);
            s.slope();
            s.needle(WHITE, [18., -54., 7., 8.], 69., 124.);
        }
        "den-hirschsprungske-samling" => {
            s.pitched(SAND, [0., 0., 41., 23.], 13.);
            s.portico(PALE, [0., 12., 18., 6.], 0., 12.);
            s.masonry(SAND, [16., -7., 10., 19.], 0., 11.);
            s.masonry(SAND, [-16., -7., 10., 19.], 0., 11.);
        }
        "elephant-gate" => {
            s.gate(BRICK, [0., 0., 21., 12.], 0., 24.);
            s.statue(STONE, [8., 7., 5., 6.], 0., 10.);
            s.statue(STONE, [-8., 7., 5., 6.], 0., 10.);
            s.statue(STONE, [8., -7., 5., 6.], 0., 10.);
            s.statue(STONE, [-8., -7., 5., 6.], 0., 10.);
            s.block(BRICK, [0., 0., 23., 13.], 24., 28.);
        }
        "frederiks-church" => {
            s.drum(SAND, [0., 0., 37., 37.], 0., 21.);
            s.rotunda(COPPER, [0., 0., 34., 34.], 21., 64.);
            s.needle(GOLD, [0., 0., 4., 6.], 63., 79.);
            s.portico(PALE, [0., 19., 23., 8.], 0., 22.);
        }
        "glyptoteket" => {
            s.pitched(BRICK, [0., 0., 85., 34.], 21.);
            s.vault(GLASS, [0., -20., 38., 44.], 14., 29.);
            s.rotunda(COPPER, [0., 0., 17., 17.], 17., 28.);
            s.portico(SAND, [0., 19., 21., 7.], 0., 19.);
        }
        "grundtvigs-church" => {
            s.nave(SAND, [0., 0., 34., 76.], 28.);
            s.masonry(PALE, [0., 32., 13., 13.], 0., 49.);
            s.masonry(SAND, [10., 32., 8., 13.], 0., 41.);
            s.masonry(SAND, [-10., 32., 8., 13.], 0., 41.);
            s.shard(SAND, [10., 32., 9., 14.], 41., 47.);
            s.shard(SAND, [-10., 32., 9., 14.], 41., 47.);
        }
        "home-of-carlsberg" => {
            s.pitched(BRICK, [0., 0., 88., 22.], 19.);
            s.pitched(BRICK, [35., 17., 21., 51.], 17.);
            s.pitched(BRICK, [-35., 17., 21., 51.], 17.);
            s.drum(RED, [21., -11., 5., 5.], 0., 52.);
            s.gate(SAND, [0., 11., 17., 7.], 0., 13.);
        }
        "kastellet" => {
            s.bastions();
            s.pitched(RED, [34., 0., 14., 86.], 14.);
            s.pitched(RED, [-34., 0., 14., 86.], 14.);
            s.pitched(GOLD, [0., -53., 44., 16.], 16.);
        }
        "palads" => {
            s.pitched(ROSE, [0., 0., 89., 24.], 19.);
            s.masonry(BLUE, [0., 9., 31., 13.], 0., 16.);
            s.rotunda(GOLD, [36., 7., 12., 12.], 14., 21.);
            s.rotunda(GOLD, [-36., 7., 12., 12.], 14., 21.);
            s.gate(COPPER, [0., 16., 17., 6.], 0., 14.);
        }
        "palmehuset" => {
            s.barrel(GLASS, [29., 0., 16., 26.], 3., 12.);
            s.barrel(GLASS, [-29., 0., 16., 26.], 3., 12.);
            s.rotunda(GLASS, [0., 0., 31., 31.], 0., 19.);
            s.masonry(WHITE, [31., 0., 19., 23.], 0., 5.);
            s.masonry(WHITE, [-31., 0., 19., 23.], 0., 5.);
        }
        "rosenborg-castle" => {
            s.pitched(BRICK, [0., 0., 51., 18.], 23.);
            s.belfry(BRICK, [21., 8., 7., 7.], 0., 35.);
            s.belfry(BRICK, [-21., 8., 7., 7.], 0., 35.);
            s.belfry(BRICK, [0., -8., 9., 9.], 0., 46.);
            s.rotunda(COPPER, [0., -8., 7., 7.], 31., 39.);
        }
        "round-tower" => {
            s.drum(BRICK, [0., 0., 15., 15.], 0., 32.);
            s.ring(DARK, Vec2::new(0., 0.), [7., 8.5], 32., 34.);
            s.rotunda(COPPER, [0., 0., 6., 6.], 32., 38.);
        }
        "royal-opera" => {
            s.curtain(GLASS, [0., 0., 83., 88.], 0., 26.);
            s.drum(SAND, [0., 32., 62., 47.], 0., 27.);
            s.block(METAL, [0., 15., 103., 129.], 27., 31.);
            s.masonry(STONE, [0., -21., 49., 44.], 30., 41.);
        }
        "skibene-pa-holmen" => {
            s.oval(TILE, [0., 0., 104., 14.], 0., 6.);
            s.masonry(METAL, [0., 0., 51., 13.], 0., 13.);
            s.needle(TILE, [5., 0., 3., 5.], 13., 29.);
            s.oval(DARK, [6., 24., 62., 9.], 0., 5.);
            s.drum(DARK, [0., 24., 6., 4.], 5., 9.);
        }
        "smk" => {
            s.pitched(BRICK, [0., 0., 115., 32.], 23.);
            s.masonry(SAND, [44., 0., 26., 39.], 0., 22.);
            s.masonry(SAND, [-44., 0., 26., 39.], 0., 22.);
            s.portico(PALE, [0., 18., 31., 8.], 0., 26.);
            s.curtain(GLASS, [0., -28., 104., 21.], 0., 22.);
        }
        "the-little-mermaid" => {
            s.oval(STONE, [0., 0., 3., 2.], 0., 1.);
            s.statue(COPPER, [0., 0., 1., 1.], 1., 2.4);
        }
        _ => return None,
    }
    Some(())
}
