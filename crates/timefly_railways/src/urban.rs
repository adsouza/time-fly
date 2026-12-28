//! Surveyed rail beds. Only modern edges use the end-year word for a
//! construction style and two six-bit heights in half metres.
use super::{
    DVec2, RailClearance, Vec3, bridge::Structure, curvature_drop_m, prelude::Vec3Swizzles,
};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Ground,
    Steel,
    Brick,
    Concrete,
    Earth,
    Monorail,
    Suspended,
    /// An early elevated railway: one row of iron columns under each track, standing in the
    /// street it runs along.
    Elevated,
}

/// How far an early elevated railway's rails ran above the street (m). New York's 1867 charter
/// asked for 14 ft (4.3 m) clear above the pavement, under a deck 1.7 m deep.
const ELEVATED_RISE_M: f32 = 6.;
/// How far the rails of an early railway's masonry arches ran above the street (m): as high as
/// today's survey has the Berlin Stadtbahn, which still stands on them.
const ARCHES_RISE_M: f32 = 8.;
/// How far above the pavement (m) a road no longer counts as the street an elevated railway's
/// columns stand in.
const STREET_M: f32 = 1.5;

#[derive(Clone, Copy, Debug)]
pub struct Survey {
    pub style: Style,
    rise: [f32; 2],
    clearance: super::Clearance,
    /// A dated line's deck, which today's survey says nothing of.
    pub early: bool,
    /// Where one of the elevated lines' own tracks lies ([`super::elevated`]).
    pub(super) deck: Option<Deck>,
}

/// A piece of an elevated line's track.
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    /// Its number in the lines' table.
    pub(super) piece: u32,
    /// How high its ends lie (m), unless on the ground.
    pub(super) level: Option<[f32; 2]>,
    /// Whether it has a handrail on its left and on its right.
    pub(super) rails: [bool; 2],
}

impl Survey {
    pub const GROUND: Self = Self {
        style: Style::Ground,
        rise: [0.; 2],
        clearance: super::Clearance::EMPTY,
        early: false,
        deck: None,
    };

    pub(super) const fn laid(style: Style, deck: Deck) -> Self {
        Self {
            style,
            deck: Some(deck),
            ..Self::GROUND
        }
    }

    /// The height (m) of an elevated line's own deck at `t` of its way, from 0 to 1.
    pub(super) fn level(&self, t: f64) -> Option<f32> {
        let [a, b] = self.deck?.level?;
        Some(a + (b - a) * t as f32)
    }

    const fn early(style: Style, rise: [f32; 2]) -> Self {
        Self {
            style,
            rise,
            clearance: super::Clearance::EMPTY,
            early: true,
            deck: None,
        }
    }

    /// The deck a dated edge's class marks ([`traffic::ELEVATED`](super::traffic::ELEVATED),
    /// [`traffic::ARCHES`](super::traffic::ARCHES)), if it ran above the street.
    pub fn dated(class: u8) -> Option<Self> {
        if class & super::traffic::ELEVATED != 0 {
            Some(Self::early(Style::Elevated, [ELEVATED_RISE_M; 2]))
        } else if class & super::traffic::ARCHES != 0 {
            Some(Self::early(Style::Brick, [ARCHES_RISE_M; 2]))
        } else {
            None
        }
    }

    /// An early line's earth bank, its rails `rise` above the ground at either end (m).
    pub fn bank(rise: [f32; 2]) -> Self {
        Self::early(Style::Earth, rise)
    }

    pub fn decode(start: u16, word: u16, class: u8) -> Option<Self> {
        if start != 0 {
            return None;
        }
        let style = match word >> 12 {
            1 => Style::Ground,
            2 => Style::Steel,
            3 => Style::Brick,
            4 => Style::Concrete,
            5 => Style::Earth,
            6 if class == super::traffic::SUSPENDED => Style::Suspended,
            6 => Style::Monorail,
            _ => return None,
        };
        Some(Self {
            style,
            clearance: super::Clearance::EMPTY,
            early: false,
            deck: None,
            rise: [
                f32::from((word >> 6) & 63) * 0.5,
                f32::from(word & 63) * 0.5,
            ]
            .map(|h| {
                if style == Style::Suspended {
                    h.max(8.)
                } else {
                    h
                }
            }),
        })
    }

    // The tail of a raised span can reach past the original surveyed ramp.
    // An embankment would block a crossing below it, so open up that span.
    pub fn adjust(original: Option<Self>, clearance: super::Clearance) -> Option<Self> {
        if clearance.is_empty() {
            return original;
        }
        let mut deck = original.unwrap_or(Self::GROUND);
        if matches!(deck.style, Style::Ground | Style::Earth) {
            deck.style = Style::Concrete;
        }
        deck.clearance = clearance;
        Some(deck)
    }

    fn base(self, t: f64) -> f32 {
        self.rise[0] + (self.rise[1] - self.rise[0]) * t as f32
    }

    pub fn at(self, t: f64) -> f32 {
        self.base(t).max(self.clearance.at(t) as f32)
    }

    pub fn clip(self, lo: f64, hi: f64) -> Self {
        Self {
            rise: [self.base(lo), self.base(hi)],
            clearance: self.clearance.clip(lo, hi),
            ..self
        }
    }
}

const IRON: [f32; 3] = [0.119, 0.092, 0.078];
const RUST: [f32; 3] = [0.255, 0.129, 0.072];
const CONCRETE: [f32; 3] = [0.45, 0.43, 0.38];
const BRICK: [f32; 3] = [0.44, 0.128, 0.062];
const GRANITE: [f32; 3] = [0.27, 0.26, 0.24];

/// The width of the granite footing under an elevated railway's column, and how far it stands
/// out of the street or the ground (m).
const FOOTING_M: f32 = 1.2;
const FOOTING_KERB_M: f32 = 0.1;
/// How far a column may stand to the side of its track (m), and the steps it is tried in.
const COLUMN_SHIFTS: i32 = 6;
const COLUMN_SHIFT_M: f32 = 0.15;

/// Where an elevated railway's column stands: how far to the side of its track, and how high
/// the street under it is above the ground (m).
#[derive(Clone, Copy, Default)]
pub(super) struct Foot {
    aside: f32,
    street: f32,
}

#[derive(Clone, Copy)]
pub struct Span {
    pub a: Vec3,
    pub b: Vec3,
    pub side: Vec3,
    pub style: Style,
    pub rise: [f32; 2],
    pub pier: bool,
    /// Whether a steel deck has a handrail on its left and on its right.
    pub rails: [bool; 2],
    /// How far to the right the outer tracks lie that stand on this one's bent (m): it has a
    /// column under the far side of each, and between them where they are far apart. A track by itself has its own.
    pub bent: Option<[f32; 2]>,
}

/// How far from its track a steel deck's column stands (m).
const COLUMN_M: f32 = 1.72;
/// The most a bent spans from column to column (m).
const BENT_SPAN_M: f32 = 13.;

// The final rail heights include terrain, grades, water crossings and ramps.
// Test against those same centre lines regardless of which tile was built first.
#[derive(Default)]
pub struct Beds {
    pub center: DVec2,
    bins: HashMap<(i32, i32), Vec<Bed>>,
}

#[derive(Clone, Copy)]
struct Bed {
    a: Vec3,
    b: Vec3,
    style: Style,
}

impl Bed {
    // Clip to the vertical reach of the support before testing the footprint.
    // A ramp can be close in plan and reach the relevant level far away.
    fn clip(self, bottom: f32, ceiling: f32) -> Option<(Vec3, Vec3)> {
        let (lo, hi) = if self.a.y <= self.b.y {
            (self.a, self.b)
        } else {
            (self.b, self.a)
        };
        if lo.y >= ceiling || hi.y <= bottom {
            return None;
        }
        if lo.y == hi.y {
            return Some((lo, hi));
        }
        let at = |y: f32| lo.lerp(hi, ((y - lo.y) / (hi.y - lo.y)).clamp(0., 1.));
        Some((at(bottom), at(ceiling)))
    }
}

// Allow for three metres of footing and six metres of vehicle height.
// Exclude the upper deck itself.
pub(super) fn clearance_heights(top: f32, rise: f32) -> [f32; 2] {
    [top - rise - 9., top - 1.]
}

impl Beds {
    pub fn add(&mut self, a: Vec3, b: Vec3) {
        self.add_track(a, b, Style::Ground);
    }

    pub(super) fn add_track(&mut self, a: Vec3, b: Vec3, style: Style) {
        for bin in RailClearance::bins_for(a.min(b).xz().as_dvec2(), a.max(b).xz().as_dvec2()) {
            self.bins.entry(bin).or_default().push(Bed { a, b, style });
        }
    }

    fn nearby(&self, p: DVec2, r: f64) -> impl Iterator<Item = &Bed> {
        RailClearance::bins_for(p - r, p + r)
            .filter_map(|key| self.bins.get(&key))
            .flatten()
    }

    pub(super) fn clear(&self, top: Vec3, rise: f32, footprint: f32) -> bool {
        // Reserve two metres either side of the track for the vehicle and
        // its overhang on curves. The footprint encloses both legs and braces.
        let [bottom, ceiling] = clearance_heights(top.y, rise);
        let radius = footprint + 2.;
        !self.nearby(top.xz().as_dvec2(), radius.into()).any(|edge| {
            let Some((a, b)) = edge.clip(bottom, ceiling) else {
                return false;
            };
            let d = (b - a).xz();
            let t = (top - a).xz().dot(d) / d.length_squared().max(1e-8);
            (a.xz() + d * t.clamp(0., 1.)).distance_squared(top.xz()) <= radius * radius
        })
    }

    /// Test a road column's shaft or cap, in uncurved region coordinates.
    pub fn overlaps_box(&self, center: Vec3, half: Vec3, yaw: f32) -> bool {
        let p = center.xz().as_dvec2() - self.center;
        let y = center.y - curvature_drop_m(p.length()) as f32;
        let axis = DVec2::from_angle(-f64::from(yaw));
        let rect = (p, axis, half.xz().as_dvec2());
        let margin = 2.;
        self.nearby(p, (rect.2 + margin).length()).any(|edge| {
            // The suspended car hangs below its beam. For other lines reserve
            // headroom above the rails and the thickness of raised decks below.
            let (below, above) = match edge.style {
                Style::Suspended => (4., 1.),
                Style::Ground => (0., 6.),
                _ => (1.5, 6.),
            };
            let Some((a, b)) = edge.clip(y - half.y - above, y + half.y + below) else {
                return false;
            };
            timefly_core::works::segment_meets_rect(
                a.xz().as_dvec2(),
                b.xz().as_dvec2(),
                rect,
                margin,
            )
        })
    }
}

pub struct Support {
    pub span: Span,
    pub arch: bool,
}

impl Span {
    pub fn footprint(&self) -> f32 {
        match self.style {
            Style::Steel => self.columns().fold(0., |far, c| f32::max(far, c.abs())) + 0.88,
            Style::Suspended => 2.4,
            Style::Monorail => 1.2,
            // The footing's corners.
            Style::Elevated => 0.85,
            _ => 2.2,
        }
    }

    /// How far to the right of the track the columns of a steel deck stand (m).
    fn columns(&self) -> impl Iterator<Item = f32> + use<> {
        let [left, right] = self.bent.unwrap_or_default();
        let (first, last) = (left - COLUMN_M, right + COLUMN_M);
        let spans = ((last - first) / BENT_SPAN_M).ceil();
        (0..=spans as u32).map(move |i| first + (last - first) * i as f32 / spans)
    }

    /// The boxes that the columns take up: their middles from the track, and how far they reach
    /// to every side.
    pub(super) fn feet(&self) -> impl Iterator<Item = (f32, f32)> + use<> {
        let own = self.bent.is_none().then_some((0., self.footprint()));
        let apart = self.bent.map(|_| self.columns().map(|c| (c, 0.5)));
        own.into_iter().chain(apart.into_iter().flatten())
    }

    /// Whether a road face passes under this span as the street its columns stand in: along
    /// the line, at the foot of a column under rails at `top`. A street that crosses the line
    /// stays open. A road face's first two corners run along the road.
    pub(super) fn street(&self, top: f32, rise: f32, face: &[Vec3; 4]) -> bool {
        let along = |v: Vec3| v.xz().normalize_or_zero();
        let level = (face[0].y + face[1].y + face[2].y + face[3].y) * 0.25;
        (self.style == Style::Elevated || self.bent.is_some())
            && along(face[1] - face[0]).dot(along(self.b - self.a)).abs() > 0.7
            && level < top - rise + STREET_M
    }

    /// Where the column under rails at `top` stands. A street's surface lies a little above the
    /// ground beside it, so a footing across the street's edge would be cut by it: the column
    /// stands far enough aside to be wholly on the street or wholly off it.
    pub(super) fn foot(&self, top: Vec3, rise: f32, roads: &[&[[Vec3; 4]]]) -> Foot {
        let streets: Vec<_> = roads
            .iter()
            .flat_map(|faces| faces.iter())
            .filter(|face| self.street(top.y, rise, face))
            .collect();
        let along = (self.b - self.a).normalize_or_zero();
        let level = |p: Vec3| {
            let on = streets.iter().filter_map(|face| level_at(face, p));
            on.fold(None, |high: Option<f32>, y| {
                Some(high.map_or(y, |h| h.max(y)))
            })
        };
        let stand = |aside: f32| {
            let half = FOOTING_M * 0.5;
            let corners = [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.), (0., 0.)]
                .map(|(u, v)| level(top + self.side * (aside + u * half) + along * (v * half)));
            let on = corners.iter().flatten().count();
            (on == 0 || on == corners.len()).then(|| Foot {
                aside,
                street: corners
                    .iter()
                    .flatten()
                    .fold(0., |high, y| f32::max(high, y - (top.y - rise))),
            })
        };
        (0..=COLUMN_SHIFTS)
            .flat_map(|i| [i, -i])
            .find_map(|i| stand(i as f32 * COLUMN_SHIFT_M))
            .unwrap_or_default()
    }
}

/// The height of a road face at `p` in plan, if it reaches there.
fn level_at(&[a, b, c, d]: &[Vec3; 4], p: Vec3) -> Option<f32> {
    [[a, b, c], [a, c, d]].into_iter().find_map(|[a, b, c]| {
        let (u, v, w) = ((b - a).xz(), (c - a).xz(), (p - a).xz());
        let area = u.perp_dot(v);
        let (s, t) = (w.perp_dot(v) / area, u.perp_dot(w) / area);
        (area.abs() > 1e-6 && s >= 0. && t >= 0. && s + t <= 1.)
            .then_some(a.y + (b.y - a.y) * s + (c.y - a.y) * t)
    })
}

impl Structure {
    // The deck is permanent. Keep just the rail-clear support candidates
    // so roads can come and go without rebuilding the deck or the trains.
    pub fn urban_span(&mut self, span: Span, beds: &Beds) -> Option<Support> {
        let Span {
            a,
            b,
            style,
            rise,
            pier,
            ..
        } = span;
        self.urban_deck(span);
        let footprint = span.footprint();
        if style == Style::Earth
            || !(pier || style == Style::Brick)
            || !beds.clear(a, rise[0], footprint)
        {
            return None;
        }
        let arch = style == Style::Brick
            && a.xz().length_squared() < 800. * 800.
            && beds.clear(b, rise[1], footprint);
        Some(Support { span, arch })
    }

    fn urban_deck(&mut self, span: Span) {
        let Span {
            a,
            b,
            side,
            style,
            rise,
            rails,
            ..
        } = span;
        let y = Vec3::Y;
        let along = (b - a).normalize_or_zero();
        let near = a.xz().length_squared() < 800. * 800.;
        let [ha, hb] = rise;
        if style == Style::Suspended {
            // The strip marks the underside of the running beam. Portal legs
            // straddle the cabin, even on the ends of surveyed approaches.
            self.beam(
                a + y * 0.45 - along * 0.06,
                b + y * 0.45 + along * 0.06,
                side,
                0.9,
                0.9,
                IRON,
            );
            return;
        }
        if style == Style::Monorail {
            // A single straddle beam and a short bearing on each pier.
            self.beam(
                a - along * 0.06 - y * 0.77,
                b + along * 0.06 - y * 0.77,
                side,
                0.88,
                1.5,
                CONCRETE,
            );
            return;
        }
        if style == Style::Earth {
            // Sloping shoulders leave the ballast visible down the centre.
            for sign in [-1., 1.] {
                let s = side * sign;
                let foot = |p: Vec3, h: f32| p + s * (2.2 + h * 0.85) - y * (h + 2.);
                self.face(
                    [
                        a + s * 1.92 - y * 0.04,
                        b + s * 1.92 - y * 0.04,
                        foot(b, hb),
                        foot(a, ha),
                    ],
                    [0.24, 0.27, 0.125],
                );
            }
            return;
        }
        let steel = matches!(style, Style::Steel | Style::Elevated);
        let color = match style {
            Style::Steel | Style::Elevated => IRON,
            Style::Brick => BRICK,
            _ => CONCRETE,
        };
        self.beam(
            a - along * 0.09 - y * 0.46,
            b + along * 0.09 - y * 0.46,
            side,
            4.16,
            0.84,
            color,
        );
        if near {
            for (sign, rail) in [(-1., rails[0]), (1., rails[1])] {
                let offset = side * (sign * 2.03);
                if steel {
                    // Flanges, stiffeners and handrails at street level.
                    if rail && a.xz().length_squared() < 300. * 300. {
                        for t in [0., 0.5] {
                            let post = a.lerp(b, t) + offset;
                            self.beam(post - y * 1.24, post + y * 0.21, side, 0.34, 0.12, IRON);
                            self.beam(post + y * 0.18, post + y, side, 0.075, 0.075, IRON);
                        }
                        self.beam(a + offset + y, b + offset + y, side, 0.085, 0.085, IRON);
                        self.beam(
                            a + offset + y * 0.21,
                            b + offset + y * 0.21,
                            side,
                            0.33,
                            0.11,
                            IRON,
                        );
                    }
                    self.beam(
                        a + offset - y * 0.52,
                        b + offset - y * 0.52,
                        side,
                        0.21,
                        1.42,
                        RUST,
                    );
                    self.beam(
                        a + offset - y * 1.24,
                        b + offset - y * 1.24,
                        side,
                        0.32,
                        0.12,
                        IRON,
                    );
                } else {
                    self.beam(a + offset, b + offset, side, 0.22, 0.42, CONCRETE);
                }
            }
        }
    }

    /// `foot` is where an elevated railway's column stands.
    pub(super) fn urban_support(&mut self, support: &Support, arch: bool, foot: Foot) {
        let Span {
            a,
            b,
            side,
            style,
            rise,
            ..
        } = support.span;
        let y = Vec3::Y;
        let along = (b - a).normalize_or_zero();
        let near = a.xz().length_squared() < 800. * 800.;
        let ha = rise[0];
        if style == Style::Suspended {
            let top = a + y * 1.1;
            for offset in [-side * 2.05, side * 2.05] {
                self.beam(
                    a + offset - y * (ha + 2.),
                    top + offset,
                    side,
                    0.32,
                    0.45,
                    IRON,
                );
            }
            self.beam(
                top - side * 2.24,
                top + side * 2.24,
                along,
                0.56,
                0.48,
                IRON,
            );
        } else if style == Style::Monorail {
            self.beam(a - y * (ha + 2.), a - y * 1.55, side, 1.1, 1.2, CONCRETE);
            self.beam(a - y * 1.85, a - y * 1.45, side, 1.8, 1.5, CONCRETE);
        } else if style == Style::Elevated {
            self.street_column(a, along, side, ha, foot, near);
        } else if arch {
            self.arch(a, b, side, rise);
        } else {
            let foot = a - y * (ha + 3.);
            if style == Style::Steel {
                for column in support.span.columns() {
                    let post = side * column;
                    self.beam(foot + post, a + post - y, side, 0.42, 0.46, IRON);
                    if near {
                        for dir in [-1., 1.] {
                            let knee = a + post - y * 3.;
                            self.beam(
                                knee,
                                a + post + along * (dir * 1.6) - y,
                                side,
                                0.28,
                                0.32,
                                RUST,
                            );
                        }
                    }
                }
                let [left, right] = support.span.bent.unwrap_or_default();
                let deep = if right > left { 0.9 } else { 0.48 };
                let under = a - y * (1.16 + deep * 0.5);
                self.beam(
                    under + side * (left - 2.14),
                    under + side * (right + 2.14),
                    along,
                    0.55,
                    deep,
                    IRON,
                );
            } else {
                let color = if style == Style::Brick {
                    BRICK
                } else {
                    CONCRETE
                };
                let width = if style == Style::Brick { 4.1 } else { 1.4 };
                self.beam(foot, a - y, side, width, 1.4, color);
                self.beam(a - y * 1.83, a - y * 0.78, side, 3.96, 1.7, color);
            }
        }
    }

    /// A single iron column under the track, on a square foot over a granite footing, its head
    /// flaring out to the girders on both sides and along the track. The rails run `rise` above
    /// the ground.
    fn street_column(
        &mut self,
        top: Vec3,
        along: Vec3,
        side: Vec3,
        rise: f32,
        foot: Foot,
        near: bool,
    ) {
        let y = Vec3::Y;
        let head = top + side * foot.aside;
        let ground = head - y * rise;
        self.beam(ground - y * 3., head - y * 1.2, side, 0.42, 0.42, IRON);
        self.beam(
            top - side * 2.14 - y * 1.4,
            top + side * 2.14 - y * 1.4,
            along,
            0.4,
            0.44,
            IRON,
        );
        if !near {
            return;
        }
        let footing = ground + y * (foot.street + FOOTING_KERB_M);
        self.beam(
            ground - y * 0.5,
            footing,
            side,
            FOOTING_M,
            FOOTING_M,
            GRANITE,
        );
        self.beam(footing, footing + y * 0.55, side, 0.74, 0.74, IRON);
        let neck = head - y * 2.9;
        for sign in [-1., 1.] {
            for (reach, across) in [
                (side * (1.9 - foot.aside * sign), along),
                (along * 1.6, side),
            ] {
                // Two straights stand in for the bracket's curve.
                let knee = head + reach * (sign * 0.4) - y * 2.0;
                self.beam(neck, knee, across, 0.2, 0.24, RUST);
                self.beam(knee, head + reach * sign - y * 1.4, across, 0.2, 0.24, RUST);
            }
        }
    }

    fn arch(&mut self, a: Vec3, b: Vec3, side: Vec3, rise: [f32; 2]) {
        let y = Vec3::Y;
        let edge = side * 2.04;
        let radius = (0.44 * a.xz().distance(b.xz())).min(3.6);
        // A solid spandrel around an open, shaded barrel vault.
        let mut last = None;
        for i in 0..=8 {
            let theta = std::f32::consts::PI * (i as f32 / 8.);
            let p = a.lerp(b, 0.5 - 0.5 * theta.cos()) - y * 0.82;
            let q = p - y * (0.42 + radius * (1. - theta.sin()));
            if let Some((top, base)) = last {
                self.face(
                    [base - edge, base + edge, q + edge, q - edge],
                    [0.19, 0.055, 0.031],
                );
                for s in [-edge, edge] {
                    self.face([top + s, p + s, q + s, base + s], BRICK);
                    let offset = s * 1.006;
                    self.face(
                        [
                            base + offset,
                            q + offset,
                            q + offset + y * 0.27,
                            base + offset + y * 0.27,
                        ],
                        [0.64, 0.29, 0.14],
                    );
                }
            }
            last = Some((p, q));
        }
        for (p, h) in [(a, rise[0]), (b, rise[1])] {
            self.beam(
                p - y * (h + 2.),
                p - y * (radius + 1.1),
                side,
                4.08,
                1.12,
                BRICK,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearance_checks_adjacent_bins_and_slopes_but_ignores_deep_tunnels() {
        let p = Vec3::new(127., 8., 0.);
        let mut beds = Beds::default();
        beds.add(Vec3::new(129., -20., -10.), Vec3::new(129., -20., 10.));
        beds.add(Vec3::new(132., 0., -10.), Vec3::new(132., 0., 10.));
        assert!(beds.clear(p, 8., 2.2));
        beds.add(Vec3::new(129., 7.2, 0.), Vec3::new(129., 5.2, 20.));
        assert!(!beds.clear(p, 8., 2.2));
    }

    #[test]
    fn historical_dates_and_unsurveyed_lines_have_no_deck() {
        assert!(Survey::decode(1900, 9999, 0).is_none());
        assert!(Survey::decode(0, 0, 0).is_none());
        assert!(Survey::decode(0, 0xffff, 0).is_none());
        assert_eq!(Survey::decode(0, 0x6410, 0).unwrap().style, Style::Monorail);
        assert!(Survey::decode(1900, 0x6410, 0).is_none());
        let suspended = Survey::decode(0, 0x6014, crate::traffic::SUSPENDED).unwrap();
        assert_eq!(suspended.style, Style::Suspended);
        assert_eq!(suspended.rise, [8., 10.]);
        let deck = Survey::decode(0, 0x5010, 0).unwrap();
        assert_eq!(deck.style, Style::Earth);
        assert_eq!(deck.clip(0.25, 0.75).rise, [2., 6.]);
        assert_eq!(deck.clip(0.75, 0.25).rise, [6., 2.]);
    }

    #[test]
    fn burnaby_carries_the_train_above_the_freeway_after_tile_clipping() {
        let points = [[49.26245, -123.02642], [49.26245, -123.02461]];
        let rail = super::super::Clearance::rail(points, 131.);
        let deck = Survey::adjust(Survey::decode(0, 0x4410, 6), rail).unwrap();
        assert!(deck.at(0.59) > 6.4 + 7.);
        let part = deck.clip(0.8, 0.4);
        assert!((part.at(0.525) - deck.at(0.59)).abs() < 1e-4);
        assert_eq!(Survey::adjust(None, rail).unwrap().style, Style::Concrete);
        assert!(Survey::adjust(None, super::super::Clearance::EMPTY).is_none());
    }
}
