//! Where the windows and doors are that `settlement.wesl` paints on a building's walls. The
//! shader draws them, pixel by pixel, from the building's seed and size; to open one, its place
//! has to be known here too, so every function twins one there and names it. The storeys the
//! windows stand in are the storeys of the rooms behind them.

use bevy_math::{Vec2, Vec3};
use timefly_settlement::kits::Facade;
use timefly_settlement::meshes::{Openings, balconies};

/// A rectangle on a wall (m: along it from the middle of its building, and up from the ground),
/// or on a floor (along x and z).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rect {
    pub lo: Vec2,
    pub hi: Vec2,
}

impl Rect {
    pub fn new(lo: impl Into<Vec2>, hi: impl Into<Vec2>) -> Self {
        Self {
            lo: lo.into(),
            hi: hi.into(),
        }
    }

    pub fn around(mid: Vec2, size: Vec2) -> Self {
        Self::new(mid - size / 2.0, mid + size / 2.0)
    }

    pub fn size(&self) -> Vec2 {
        self.hi - self.lo
    }

    pub fn mid(&self) -> Vec2 {
        (self.lo + self.hi) / 2.0
    }

    /// The part of it within `other`, empty (with a negative size) where they don't meet.
    pub fn within(&self, other: &Rect) -> Rect {
        Rect::new(self.lo.max(other.lo), self.hi.min(other.hi))
    }

    /// It with every side moved out by `by` (in, below zero).
    pub fn grown(&self, by: f32) -> Rect {
        Rect::new(self.lo - by, self.hi + by)
    }

    pub fn meets(&self, other: &Rect) -> bool {
        let s = self.within(other).size();
        s.x > 0.0 && s.y > 0.0
    }

    pub fn holds(&self, p: Vec2) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PaneKind {
    Window,
    Door,
}

/// A window or a door painted on a wall.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Pane {
    pub rect: Rect,
    pub kind: PaneKind,
}

/// A wall as the shader is told of it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Wall {
    /// Its [`Openings`], by number.
    pub code: u8,
    /// The farthest it reaches from the middle of its building, along it (m).
    pub half: f32,
    /// Its building's height (m).
    pub height: f32,
    /// The height (m) its windows stop at, where it has one of its own.
    pub head: f32,
    pub facade: Facade,
    /// Its building's seed: the low 24 bits, as the shader reads them.
    pub seed: u32,
}

/// `pcg` in the shader.
pub fn pcg(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

/// `unit` in the shader: a hash of `seed` in [0, 1).
pub fn unit(seed: u32) -> f32 {
    (pcg(seed) >> 8) as f32 / 16_777_216.0
}

/// WGSL's `round`: halves go to the even number.
fn round(x: f32) -> f32 {
    x.round_ties_even()
}

const TOWER_M: f32 = 45.0;

fn is(code: u8, one_of: &[Openings]) -> bool {
    one_of.iter().any(|&o| o as u8 == code)
}

/// Whether a wall of this code has balconies: `balcony` in the shader.
pub fn balconied(code: u8) -> bool {
    is(code, &[Openings::Recessed, Openings::Projecting])
}

impl Wall {
    /// `house` in the shader: a modern kit's house.
    fn house(&self) -> bool {
        self.facade != Facade::Plain && is(self.code, &[Openings::Door, Openings::Windows])
    }

    /// `modern` in the shader, for the walls of a single building near by.
    fn modern(&self) -> bool {
        let urban = matches!(self.facade, Facade::Windows | Facade::Glazed);
        self.house()
            || balconied(self.code)
            || (urban && is(self.code, &[Openings::Curtain, Openings::Flats]))
    }

    /// The doors and windows painted on it.
    pub fn panes(&self) -> Vec<Pane> {
        if self.modern() {
            return self.facade_panes();
        }
        if is(self.code, &[Openings::SashFront, Openings::SashRear]) {
            return self.town_panes();
        }
        if is(self.code, &[Openings::TimberWall]) {
            return self.timber_panes();
        }
        if let Some(rows) = self.rowhouse() {
            return rows;
        }
        self.small_panes()
    }

    /// The heights (m) of the floors its windows are set out for, from the ground's. Every
    /// storey reaches up to the next one's floor, the last to the top of the wall.
    pub fn floors(&self) -> Vec<f32> {
        if self.modern() {
            let (_, pitch) = self.facade_grid();
            return (0..pitch.1).map(|k| k as f32 * pitch.0.y).collect();
        }
        if is(self.code, &[Openings::SashFront, Openings::SashRear]) {
            let floors = round(self.head / 3.05).max(1.0);
            return (0..floors as u32)
                .map(|k| k as f32 * self.head / floors)
                .collect();
        }
        if is(self.code, &[Openings::TimberWall]) {
            let floors = round(self.head / 2.6).max(1.0) as u32;
            return (0..floors).map(|k| k as f32 * 2.6).collect();
        }
        if is(
            self.code,
            &[Openings::BrownstoneFront, Openings::BrownstoneRear],
        ) {
            return [0.0, 0.16, 0.46, 0.69].map(|y| y * self.height).to_vec();
        }
        if is(self.code, &[Openings::MarbleFront]) {
            let up: &[f32] = if self.height < LOW_ROWHOUSE_M {
                &[0.1, 0.55]
            } else {
                &[0.1, 0.40, 0.70]
            };
            return up.iter().map(|y| y * self.height).collect();
        }
        if self.height >= TWO_STOREYS_M {
            return vec![0.0, (self.high_sill() - 0.9).clamp(2.2, 3.4)];
        }
        vec![0.0]
    }

    /// The bays and storeys of `facade_colour`: the size of one, and how many storeys there are.
    fn facade_grid(&self) -> (f32, (Vec2, u32)) {
        let house = self.house();
        let h = self.height * if house { 0.75 } else { 1.0 };
        let tower = self.tower();
        let span = 2.0 * self.half;
        let bays = if balconied(self.code) {
            balconies::bays(span) as f32
        } else {
            round(span / if tower { 1.55 } else { 3.25 }).max(1.0)
        };
        let floors = round(h / if tower { 3.6 } else { 3.1 }).max(1.0);
        (bays, (Vec2::new(span / bays, h / floors), floors as u32))
    }

    fn tower(&self) -> bool {
        !self.house() && self.facade == Facade::Glazed && self.height >= TOWER_M
    }

    /// `facade_colour`.
    fn facade_panes(&self) -> Vec<Pane> {
        let (house, tower) = (self.house(), self.tower());
        let h = self.height * if house { 0.75 } else { 1.0 };
        if self.half < 0.9 || h < 2.5 {
            return Vec::new();
        }
        let (bays, (pitch, floors)) = self.facade_grid();
        let style = pcg(self.seed ^ 0x3c6e_f372);
        let wide = !house && h > 8.0 && style & 4 != 0;
        let mut out = Vec::new();
        for level in 0..floors {
            let (sill, head) = match (tower, level) {
                (true, 0) => (0.045, 0.94),
                (true, _) => (0.17, 0.94),
                _ => (0.245, 0.82),
            };
            for bay in 0..bays as u32 {
                // The doors to the balconies.
                let sliding = balconied(self.code)
                    && level > 0
                    && balconies::has_doors(2.0 * self.half, bay as usize);
                let sill = if sliding { 0.055 } else { sill };
                let margin = match (tower, wide || sliding) {
                    (true, _) => 0.04,
                    (_, true) => 0.105,
                    _ => 0.215,
                };
                let at = Vec2::new(bay as f32 * pitch.x - self.half, level as f32 * pitch.y);
                let door =
                    self.code == Openings::Door as u8 && level == 0 && bay == (bays * 0.5) as u32;
                out.push(if door {
                    let mid = at.x + pitch.x / 2.0;
                    Pane {
                        rect: Rect::new([mid - 0.47, 0.0], [mid + 0.47, 2.07]),
                        kind: PaneKind::Door,
                    }
                } else {
                    Pane {
                        rect: Rect::new(
                            at + pitch * Vec2::new(margin, sill),
                            at + pitch * Vec2::new(1.0 - margin, head),
                        ),
                        kind: PaneKind::Window,
                    }
                });
            }
        }
        out
    }

    /// `town_wall`.
    fn town_panes(&self) -> Vec<Pane> {
        let span = 2.0 * self.half;
        if span < 1.6 || self.head < 2.4 {
            return Vec::new();
        }
        let floors = round(self.head / 3.05).max(1.0);
        let bays = round(span / 2.15).max(1.0);
        let pitch = Vec2::new(span / bays, self.head / floors);
        let margin = 0.5 - 0.5 * (1.05 / pitch.x).min(0.62);
        let front = self.code == Openings::SashFront as u8;
        let shop = unit(self.seed ^ 0x7c3a_21e5) < 0.2;
        let door = ((unit(self.seed ^ 0x1f83_d9ab) * 2.0).floor() * (bays - 1.0)) as u32;
        let mut out = Vec::new();
        for level in 0..floors as u32 {
            let top = if level >= 2 { 0.74 } else { 0.86 };
            for bay in 0..bays as u32 {
                let at = Vec2::new(bay as f32 * pitch.x - self.half, level as f32 * pitch.y);
                let ground = front && level == 0;
                if ground && !shop && bay == door {
                    let mid = at.x + pitch.x / 2.0;
                    out.push(Pane {
                        rect: Rect::new([mid - 0.5, 0.0], [mid + 0.5, 2.12]),
                        kind: PaneKind::Door,
                    });
                    continue;
                }
                let (across, up) = if ground && shop {
                    (0.1, [0.28, 0.76])
                } else {
                    (margin, [0.27, top])
                };
                out.push(Pane {
                    rect: Rect::new(
                        at + pitch * Vec2::new(across, up[0]),
                        at + pitch * Vec2::new(1.0 - across, up[1]),
                    ),
                    kind: PaneKind::Window,
                });
            }
        }
        out
    }

    /// `timber_wall`: casements in every other middle panel.
    fn timber_panes(&self) -> Vec<Pane> {
        let panels = round(2.0 * self.half / 1.25).max(2.0);
        let pitch = Vec2::new(2.0 * self.half / panels, 2.6);
        let floors = (self.head / pitch.y).ceil() as u32;
        let mut out = Vec::new();
        for level in 0..floors {
            for panel in (1..panels as u32 - 1).step_by(2) {
                let at = Vec2::new(panel as f32 * pitch.x - self.half, level as f32 * pitch.y);
                let hi = at + pitch * Vec2::new(0.88, 0.88);
                if hi.y < self.head {
                    out.push(Pane {
                        rect: Rect::new(at + pitch * Vec2::new(0.12, 0.5), hi),
                        kind: PaneKind::Window,
                    });
                }
            }
        }
        out
    }

    /// `brownstone`, on the front stretched as `marble_storeys` has it where it is of marble.
    /// `None` for any other wall.
    fn rowhouse(&self) -> Option<Vec<Pane>> {
        let marble = self.code == Openings::MarbleFront as u8;
        let front = marble || self.code == Openings::BrownstoneFront as u8;
        if !front && self.code != Openings::BrownstoneRear as u8 {
            return None;
        }
        // (its foot, its head) as shares of the high-stoop front.
        let rows = [(0.0, 0.127), (0.204, 0.397), (0.504, 0.654), (0.734, 0.884)];
        let two = marble && self.height < LOW_ROWHOUSE_M;
        let up = |y: f32| self.height * if marble { marble_height(y, two) } else { y };
        let bay = 2.0 * self.half / 3.0;
        let mut out = Vec::new();
        for (row, (foot, head)) in rows.into_iter().enumerate() {
            // A marble house's basement barely shows, and one of two storeys has no third row.
            if marble && (row == 0 || (two && row == 2)) {
                continue;
            }
            for k in 0..3 {
                let door = front && row == 1 && k == 0;
                let mid = (k as f32 + 0.5) * bay - self.half;
                let radius = bay * if door { 0.30 } else { 0.245 };
                let foot = if door { 0.16 } else { foot };
                out.push(Pane {
                    rect: Rect::new([mid - radius, up(foot)], [mid + radius, up(head)]),
                    kind: if door {
                        PaneKind::Door
                    } else {
                        PaneKind::Window
                    },
                });
            }
        }
        Some(out)
    }

    /// The sill (m) of `opening`'s high windows.
    fn high_sill(&self) -> f32 {
        (0.62 * self.height).max(2.3)
    }

    /// `opening`: a doorway, and small windows set high.
    fn small_panes(&self) -> Vec<Pane> {
        let (code, h) = (self.code, self.height);
        let shelter = is(code, &[Openings::ShelterDoor]);
        let mut out = Vec::new();
        if code == 0 || code > 4 {
            return out;
        }
        let door_x = (unit(self.seed ^ 0x9e37_79b9) * 2.0 - 1.0) * (self.half - 1.0).max(0.0);
        let has_door = shelter || is(code, &[Openings::Door]);
        if has_door {
            let top = if shelter {
                (0.4 * h).min(1.5)
            } else {
                (0.7 * h).min(2.0)
            };
            out.push(Pane {
                rect: Rect::new([door_x - 0.45, 0.0], [door_x + 0.45, top]),
                kind: PaneKind::Door,
            });
        }
        if shelter {
            return out;
        }
        let court = is(code, &[Openings::Courtyard]);
        let mut sills = vec![self.high_sill()];
        if court && h >= 3.2 {
            sills.push(1.2);
        }
        let spacing = if court { 2.2 } else { 3.0 };
        let chance = match code {
            3 => 0.9,
            1 => 0.6,
            _ => 0.8,
        };
        let cells = (2.0 * self.half / spacing).floor();
        for y in sills {
            if y + 0.45 > h - 0.25 {
                continue;
            }
            for k in 0..cells as u32 {
                let mid = (k as f32 + 0.5 - 0.5 * cells) * spacing;
                let drawn = self.seed
                    ^ k.wrapping_mul(0x85eb_ca6b)
                    ^ u32::from(code).wrapping_mul(0xc2b2_ae35)
                    ^ ((y * 8.0) as u32).wrapping_mul(0x27d4_eb2f);
                if (has_door && (mid - door_x).abs() < 1.2) || unit(drawn) >= chance {
                    continue;
                }
                out.push(Pane {
                    rect: Rect::new([mid - 0.25, y], [mid + 0.25, y + 0.45]),
                    kind: PaneKind::Window,
                });
            }
        }
        out
    }
}

const TWO_STOREYS_M: f32 = 5.5;
const LOW_ROWHOUSE_M: f32 = 8.8;

/// `marble_storeys` the other way: where the height `y` of the high-stoop front stands on a
/// marble-stepped one (`two` for one of two storeys), both as shares of the whole.
fn marble_height(y: f32, two: bool) -> f32 {
    let first = if two { 0.55 } else { 0.40 };
    let between = |[a, b]: [f32; 2], [from, to]: [f32; 2]| from + (y - a) / (b - a) * (to - from);
    if y < 0.16 {
        between([0.0, 0.16], [0.0, 0.1])
    } else if y < 0.46 {
        between([0.16, 0.46], [0.1, first])
    } else if y < 0.69 {
        between([0.46, 0.69], [first, 0.70])
    } else {
        between([0.69, 1.0], [if two { first } else { 0.70 }, 1.0])
    }
}

/// The horizontal axis (`x` is 0, `z` 2) an upright wall facing `normal` runs along.
pub fn along(normal: Vec3) -> usize {
    timefly_settlement::meshes::face_axes(normal).0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader has no tests of its own to say that a window has moved: these are the lines of
    /// it that this module twins. When one changes, change its twin here with it.
    #[test]
    fn the_shader_still_paints_the_windows_this_finds() {
        let shader = include_str!("../../timefly/assets/shaders/settlement.wesl");
        let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let shader = flat(shader);
        for line in [
            // `opening`
            "let door_x = (unit(seed ^ 0x9e3779b9u) * 2.0 - 1.0) * max(half - 1.0, 0.0);",
            "min(DOOR_HEIGHT, 0.7 * height), min(SHELTER_DOOR_HEIGHT, 0.8 * 0.5 * height),",
            "let upper = max(DOOR_HEIGHT + 0.3, 0.62 * height);",
            "let lower = select(-1.0, GROUND_WINDOW_SILL, code == 3u && height >= 3.2);",
            "if y0 + WINDOW_HEIGHT > height - 0.25",
            "let spacing = select(3.0, 2.2, code == 3u);",
            "let chance = select(select(0.8, 0.6, code == 1u), 0.9, code == 3u);",
            "const DOOR_HALF_WIDTH: f32 = 0.45;",
            "const DOOR_HEIGHT: f32 = 2.0;",
            "const SHELTER_DOOR_HEIGHT: f32 = 1.5;",
            "const WINDOW_WIDTH: f32 = 0.5;",
            "const WINDOW_HEIGHT: f32 = 0.45;",
            "const GROUND_WINDOW_SILL: f32 = 1.2;",
            // `town_wall`
            "let floors = max(1.0, round(head / 3.05));",
            "let pitch = vec2<f32>(span / max(1.0, round(span / 2.15)), head / floors);",
            "let top = select(0.86, 0.74, level > 1.5); let sill = 0.27;",
            "let margin = 0.5 - 0.5 * min(1.05 / pitch.x, 0.62);",
            // `timber_wall`
            "let panels = max(2.0, round(2.0 * half / 1.25));",
            "glass_share = filtered_band(x, px.x, 1.0, 0.12, 0.88) * filtered_band(p.y / pitch.y, px.y, 1.0, 0.5, 0.88);",
            // `brownstone`
            "let bottom = select(select(0.46, 0.69, y >= 0.69), select(0.16, 0.0, basement), y < 0.46);",
            "let foot = bottom + select(0.044, 0.0, door);",
            "let head = select(select(bottom + 0.194, 0.397, parlour), 0.127, basement);",
            "let radius = bay * select(0.245, 0.30, door);",
            // `facade_colour`
            "let h = select(height, height * 0.75, house);",
            // (`classes` are a school's walls, which no home has.)
            "let room = select(select(vec2<f32>(3.25, 3.1), vec2<f32>(1.55, 3.6), tower), CLASSROOM_M, classes);",
            "let floors = max(1.0, round(h / room.y));",
            "let wide = !house && !classes && h > 8.0 && (style & 4u) != 0u;",
            "let margin = select(select(select(0.215, 0.105, wide || sliding), 0.04, tower), 0.09, classes);",
            "let sill = select(0.245, select(0.17, 0.045, floor_id == 0u), tower);",
            "let head = select(select(0.82, 0.94, tower), 0.88, classes);",
            "let slab = balcony != 0u && span > SLAB_M;",
            "let balcony_bays = select(7.0, select(16.0, 26.0, span > LONG_SLAB_M), slab);",
            "let bays = select(max(1.0, round(span / room.x)), balcony_bays, balcony != 0u);",
            "let sliding = balcony != 0u && floor_id > 0u && select(bay == 1u || bay == 5u, bay % 5u != 0u, slab);",
            "let up = filtered_band(uv.y, pixel.y, 1.0, select(sill, 0.055, sliding), head);",
            "let classes = code == CLASSROOMS && u32(in.part.x) == 0u && abs(face.y) < 0.5;",
            "let modern = classes || balcony != 0u || house",
            "out.openings.y = scale.x * 0.5;",
            "if front && floor_id == 0u && bay == u32(bays * 0.5) {",
            "return (word >> 22u) ^ word;",
        ] {
            assert!(
                shader.contains(&flat(line)),
                "settlement.wesl no longer has: {line}"
            );
        }
        assert!(shader.contains(&format!("const TWO_STOREYS_M: f32 = {TWO_STOREYS_M:?};")));
        assert!(shader.contains(&format!("const LOW_ROWHOUSE_M: f32 = {LOW_ROWHOUSE_M:?};")));
        assert!(shader.contains(&format!("const FACADE_TOWER_M: f32 = {TOWER_M:?};")));
        for (name, wide) in [
            ("SLAB_M", balconies::SLAB_M),
            ("LONG_SLAB_M", balconies::LONG_SLAB_M),
        ] {
            assert!(shader.contains(&format!("const {name}: f32 = {wide:?};")));
        }
    }

    /// Its twin leaves out a school's classroom windows, as no school opens as a home.
    #[test]
    fn no_school_is_a_home() {
        use timefly_settlement::meshes::MESHES;
        for name in [
            "School",
            "BoardSchool",
            "WoodenSchool",
            "SchoolFront",
            "SchoolWing",
        ] {
            let mesh = MESHES.iter().position(|m| *m == name).expect(name) as u16;
            assert_eq!(crate::shell::shell(mesh, Vec3::splat(20.0)), None, "{name}");
        }
    }

    /// A marble front's storeys are the high-stoop one's squeezed; one of two storeys has nothing
    /// of the third row.
    #[test]
    fn a_marble_fronts_storeys_keep_their_order() {
        for two in [false, true] {
            let shares = (0..=100).map(|k| k as f32 / 100.0);
            let shares = shares.filter(|y| !(two && (0.46..0.69).contains(y)));
            let heights: Vec<f32> = shares.map(|y| marble_height(y, two)).collect();
            assert!(heights.is_sorted());
            assert_eq!((heights[0], heights[heights.len() - 1]), (0.0, 1.0));
        }
    }
}
