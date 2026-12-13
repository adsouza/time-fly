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
        _ => return None,
    }
    Some(())
}
