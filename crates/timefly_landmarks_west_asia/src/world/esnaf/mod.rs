//! Turkey, the fourth lot. There's an island with a castle on, an island with a church on, and some men who've been asleep for three hundred years.
use super::anadolu::{HORSE, MARBLE, SHEEP, TILE, arches, cottage, panes, seats};
use super::beylik::{LEAD, keep, minaret, walls};
use super::decapolis::{bits, crowd, flat};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    DARK as SHADE, LOW, beast, bush, canoe, ease, ground, mix, odd, slow, tone,
};

mod isles;
mod saints;
mod waters;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "korykos-sea-castle" => isles::korykos(s),
        "akdamar-church" => isles::akdamar(s),
        "canakkale-martyrs-memorial" => isles::memorial(s),
        "eflatun-pinar" => waters::eflatun(s),
        "titus-tunnel" => waters::titus(s),
        "iznik-green-mosque" => saints::iznik(s),
        "nusaybin-mor-yakup" => saints::yakup(s),
        "ahi-evran-lodge" => saints::ahi(s),
        "eshab-i-kehf" => saints::sleepers(s),
        "tillo-fakirullah-tomb" => saints::fakirullah(s),
        "mudurnu" => waters::mudurnu(s),
        "stratonikeia" => waters::stratonikeia(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// How far in from the edge of a shape a spot is. It's less than nothing if you're in the sea.
pub(super) fn inside(edge: &[[f32; 2]], p: Vec2) -> f32 {
    let (mut d, mut within) = (f32::MAX, false);
    for (i, a) in edge.iter().enumerate() {
        let (a, b) = (Vec2::from(*a), Vec2::from(edge[(i + 1) % edge.len()]));
        let v = b - a;
        let t = ((p - a).dot(v) / v.length_squared()).clamp(0., 1.);
        d = d.min((p - a - t * v).length());
        if (a.y > p.y) != (b.y > p.y) && p.x < v.x * (p.y - a.y) / v.y + a.x {
            within = !within;
        }
    }
    if within { d } else { -d }
}

/// The sea, which is lighter at the edge. `d` is how far out.
pub(super) fn sea(d: f32) -> Colour {
    mix([82, 162, 168], [28, 88, 122], ease(0., 55., d))
}
