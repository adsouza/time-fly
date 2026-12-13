use super::*;
pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "875-north-michigan-avenue" => {
            s.hancock();
        }
        _ => return None,
    }
    Some(())
}
