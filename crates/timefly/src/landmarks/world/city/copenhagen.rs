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
        _ => return None,
    }
    Some(())
}
