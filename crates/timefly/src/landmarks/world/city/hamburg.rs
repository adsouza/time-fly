use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "rathaus" => {
            s.pitched(STONE, [0., 0., 115., 32.], 29.);
            s.dial(SAND, [0., 8., 15., 15.], 0., 112.);
            s.belfry(STONE, [51., 10., 8., 8.], 0., 43.);
            s.belfry(STONE, [-51., 10., 8., 8.], 0., 43.);
            s.portico(PALE, [0., 18., 24., 7.], 0., 23.);
        }
        "st-michaelis-church" => {
            s.nave(BRICK, [0., 0., 51., 75.], 29.);
            s.dial(BRICK, [0., 33., 14., 14.], 0., 92.);
            s.needle(COPPER, [0., 33., 10., 14.], 92., 132.);
        }
        _ => return None,
    }
    Some(())
}
