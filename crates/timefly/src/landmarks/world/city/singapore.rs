use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "anderson-bridge" => {
            s.arcades(METAL, [0., 0., 70., 26.], 0., 5., 3);
            s.anderson();
        }
        "apple-marina-bay-sands" => {
            s.oval(TILE, [0., 0., 32., 32.], 0., 3.);
            s.vault(GLASS, [0., 0., 32., 32.], 3., 18.);
            s.ring(METAL, Vec2::new(0., 0.), [15., 16.], 3., 4.);
        }
        "artscience-museum" => {
            s.drum(METAL, [0., 0., 31., 31.], 0., 16.);
            s.lotus();
        }
        _ => return None,
    }
    Some(())
}
