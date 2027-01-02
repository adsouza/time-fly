//! Sand, and a road across it, and then another road, because everybody was going to the same place from different ends.
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bird, bush, camel, dhow, ease, folk, ground, mix, odd,
    palm, slow, tent, thorn, tone,
};

mod roads;
mod villages;
mod wells;
mod wilds;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "zee-ain" => villages::zee_ain(s),
        "rijal-almaa" => villages::rijal(s),
        "kherfi-beehives" => villages::hives(s),
        "al-azlam-fort" => roads::azlam(s),
        "al-muazzam-fort" => roads::muazzam(s),
        "al-buwayr-station" => roads::buwayr(s),
        "al-jumaymah-pool" => wells::jumaymah(s),
        "haddaj-well" => wells::haddaj(s),
        "samallaqi-dam" => wells::samallaqi(s),
        "dammam-well-seven" => wells::seven(s),
        "khaybar-kite" => wilds::kite(s),
        "farasan-islands" => wilds::farasan(s),
        "wadi-al-disah" => wilds::disah(s),
        "haql-reef" => wilds::reef(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A bit of ground that's mostly sand.
fn sand(p: Vec2) -> Colour {
    mix([222, 192, 146], [196, 158, 114], 0.5 + 0.8 * slow(p, 0.045))
}

/// A line of camels with people beside them. It's a long way, so they've brought everything.
fn caravan(s: &mut Site, n: usize, from: Vec2, to: Vec2, high: impl Fn(Vec2) -> f32) {
    let way = (to - from).to_angle();
    for i in 0..n {
        let p = from.lerp(to, i as f32 / n as f32) + 1.4 * Vec2::new(odd(i), odd(i + 9));
        let y = high(p);
        camel(s, p, -way, y);
        if s.near() {
            let c: Colour = [[186, 62, 52], [72, 92, 142], [226, 206, 166]][i % 3];
            s.block(c, [p.x, p.y, 0.9, 1.3], y + 1.9, y + 2.4);
        }
        if i % 3 == 0 {
            folk(s, &[(p.x + 1.2, p.y + 1.8)], y);
        }
    }
}
