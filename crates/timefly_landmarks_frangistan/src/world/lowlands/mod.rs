//! The Low Countries: squares of gilded guild houses, bell towers that belonged to towns and not to
//! churches, quiet courts, and what coal and flint left behind.
use super::france::fronts::{corners, tone};
use super::france::{COPPER, DARK, FLAGS, GOLD, LEAD, LOW, OAK, SLATE, TURF, facing};
use super::france_range::{Range, Top, Walls};

use super::*;

mod beemster;
mod beguinage;
mod bock;
mod bruges;
mod eisinga;
mod gables;
mod ghent;
mod hornu;
mod horta;
mod kinderdijk;
mod lifts;
mod nelle;
mod pampus;
mod plantin;
mod schokland;
mod schroder;
mod square;
mod stoclet;
mod tournai;
mod wortel;
mod wouda;

use gables::{Gable, House};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "brussels-grand-place" => square::grand_place(s),
        "bruges-belfry" => bruges::belfry(s),
        "tournai-cathedral" => tournai::cathedral(s),
        "ghent-belfry" => ghent::belfry(s),
        "bruges-beguinage" => beguinage::court(s),
        "plantin-moretus-house" => plantin::house(s),
        "horta-house" => horta::house(s),
        "stoclet-palace" => stoclet::palace(s),
        "canal-du-centre-lift" => lifts::lift(s),
        "grand-hornu" => hornu::works(s),
        "wortel-colony" => wortel::colony(s),
        "kinderdijk-pumping-stations" => kinderdijk::head(s),
        "van-nelle-factory" => nelle::factory(s),
        "rietveld-schroder-house" => schroder::house(s),
        "wouda-pumping-station" => wouda::station(s),
        "beemster-unicorn-farm" => beemster::farm(s),
        "schokland-island" => schokland::island(s),
        "fort-pampus" => pampus::fort(s),
        "eisinga-planetarium" => eisinga::house(s),
        "luxembourg-bock" => bock::rock(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BRICK: Colour = [158, 92, 70];
const BRICK_DARK: Colour = [132, 78, 62];
const SAND: Colour = [214, 200, 168];
const PANE: Colour = [62, 70, 82];
const TILES: Colour = [166, 84, 62];
const COBBLES: Colour = [150, 146, 138];
const LEAVES: [Colour; 2] = [[84, 116, 62], [104, 132, 74]];

/// A broad tree on a bare trunk, `high` metres tall, at `p`.
pub(super) fn tree(s: &mut Site, p: Vec2, high: f32, i: usize) {
    let r = 0.32 * high;
    s.post(
        OAK,
        p,
        &[(0.035 * high, 0.), (0.025 * high, 0.45 * high)],
        s.steps(6, 4, 3),
    );
    let line = [
        (0.3 * r, 0.32 * high),
        (0.95 * r, 0.5 * high),
        (r, 0.68 * high),
        (0.62 * r, 0.9 * high),
        (0., high),
    ];
    s.post(LEAVES[i % 2], p, &line, s.steps(9, 7, 5));
}

/// A pointed arch of dark glass with bars of stone in it.
fn tracery(s: &mut Site, stone: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
    s.light(PANE, at, out, [wide, high], true);
    if !s.full() {
        return;
    }
    let across = point(out.perp(), 0.);
    let base = at + point(out * 0.12, 0.);
    let r = (0.05 * wide).clamp(0.05, 0.16);
    s.rod(stone, base, base + Vec3::Y * 0.94 * high, r);
    let y = Vec3::Y * 0.5 * high;
    s.rod(
        stone,
        base + y - across * 0.48 * wide,
        base + y + across * 0.48 * wide,
        r,
    );
}

impl Site<'_> {
    /// A window with straight sides and a flat top: its colour, the middle of its foot on the wall, which
    /// way the wall looks, and how wide and high it is.
    pub(super) fn square_pane(&mut self, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
        let a = at + point(out * 0.02, 0.);
        let across = point(out.perp(), 0.) * 0.5 * wide;
        let up = Vec3::Y * high;
        let quad = [a - across, a + across, a + across + up, a - across + up];
        face(self.m.part(c), &quad, point(out, 0.));
    }
}
