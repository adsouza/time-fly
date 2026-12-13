use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "berlin-cathedral" => {
            s.masonry(STONE, [0., 0., 69., 67.], 0., 34.);
            s.rotunda(COPPER, [0., 0., 37., 37.], 34., 84.);
            s.rotunda(COPPER, [27., 25., 14., 14.], 33., 59.);
            s.rotunda(COPPER, [-27., 25., 14., 14.], 33., 59.);
            s.rotunda(COPPER, [27., -25., 14., 14.], 33., 55.);
            s.rotunda(COPPER, [-27., -25., 14., 14.], 33., 55.);
            s.needle(GOLD, [0., 0., 3., 5.], 84., 98.);
        }
        "berlin-central-station" => {
            s.curtain(GLASS, [0., 0., 207., 64.], 0., 11.);
            s.barrel(GLASS, [0., 0., 68., 171.], 11., 32.);
            s.curtain(GLASS, [54., 0., 28., 141.], 0., 43.);
            s.curtain(GLASS, [-54., 0., 28., 141.], 0., 43.);
        }
        "berliner-funkturm" => {
            s.truss(TILE, [0., 0., 27., 27.], 0., 147.);
            s.block(METAL, [0., 0., 13., 12.], 51., 57.);
            s.block(TILE, [0., 0., 9., 9.], 121., 126.);
        }
        "haus-der-kulturen-der-welt" => {
            s.oval(PALE, [0., 0., 78., 52.], 0., 13.);
            s.sail(WHITE, [0., 0., 94., 61.], 9., 27.);
            s.sail(WHITE, [0., -22., 94., 53.], 8., 23.);
        }
        "konzerthaus" => {
            s.pitched(SAND, [0., 0., 74., 43.], 31.);
            s.portico(PALE, [0., 24., 31., 12.], 0., 32.);
            s.stairs([0., 42., 29., 24.], 0., 8.);
            s.statue(COPPER, [0., 0., 6., 6.], 31., 38.);
        }
        "memorial-to-the-murdered-jews-of-europe" => {
            s.stelae();
        }
        "olympiastadion-berlin" => {
            s.field(STONE, [0., 0., 221., 276.], 0., 26.);
            s.ring(WHITE, Vec2::new(0., 0.), [84.5, 112.], 26., 33.);
            s.masonry(STONE, [17., 135., 8., 8.], 0., 39.);
            s.masonry(STONE, [-17., 135., 8., 8.], 0., 39.);
        }
        "pergamon-museum" => {
            s.masonry(SAND, [47., 0., 35., 111.], 0., 22.);
            s.masonry(SAND, [-47., 0., 35., 111.], 0., 22.);
            s.masonry(PALE, [0., -36., 117., 43.], 0., 28.);
            s.portico(PALE, [0., -10., 42., 12.], 0., 23.);
        }
        "reichstag-building" => {
            s.masonry(PALE, [0., 0., 137., 96.], 0., 28.);
            s.masonry(STONE, [54., 37., 23., 22.], 0., 36.);
            s.masonry(STONE, [-54., 37., 23., 22.], 0., 36.);
            s.masonry(STONE, [54., -37., 23., 22.], 0., 36.);
            s.masonry(STONE, [-54., -37., 23., 22.], 0., 36.);
            s.vault(GLASS, [0., 0., 40., 40.], 28., 47.);
            s.portico(PALE, [0., 51., 47., 12.], 0., 33.);
        }
        "schloss-charlottenburg" => {
            s.pitched(SAND, [0., 0., 172., 30.], 22.);
            s.pitched(SAND, [77., 35., 21., 87.], 19.);
            s.pitched(SAND, [-77., 35., 21., 87.], 19.);
            s.rotunda(COPPER, [0., 0., 17., 17.], 21., 44.);
            s.needle(GOLD, [0., 0., 3., 6.], 43., 50.);
        }
        "victory-column" => {
            s.oval(STONE, [0., 0., 28., 28.], 0., 8.);
            s.column(SAND, [0., 0., 15., 15.], 8., 60.);
            s.statue(GOLD, [0., 0., 5., 5.], 59., 67.);
        }
        _ => return None,
    }
    Some(())
}
