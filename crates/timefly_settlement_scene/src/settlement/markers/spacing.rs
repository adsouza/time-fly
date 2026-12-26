//! Screen-space separation for the globe. Candidates stay at their recorded coordinates.
use super::{Glyph, MarkerDot};
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{EARTH_RADIUS_KM, geo_to_render};
use timefly_core::region::noise::hash3;
use timefly_core::settlement::documented::historical_markers;

const MIN_SPACING_PX: f32 = 8.;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct GlobeView {
    eye: Vec3,
    clip_from_world: Mat4,
    size: Vec2,
}

impl GlobeView {
    pub(super) fn from_camera(camera: &Camera, pose: &Transform) -> Option<Self> {
        let size = camera.logical_viewport_size()?;
        (camera.is_active && size.min_element() > 0.).then(|| Self {
            eye: pose.translation,
            clip_from_world: camera.clip_from_view() * pose.to_matrix().inverse(),
            size,
        })
    }

    fn project(&self, point: Vec3) -> Option<Vec2> {
        // Match the shader's horizon test. Its depth bias is along the eye ray.
        if (self.eye - point).dot(point) <= 0. {
            return None;
        }
        let clip = self.clip_from_world * point.extend(1.);
        if clip.w <= 0. || clip.xy().abs().max_element() > clip.w {
            return None;
        }
        Some((clip.xy() / clip.w + Vec2::ONE) * (0.5 * self.size))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Representation {
    Hidden,
    Single,
    Group,
}

#[derive(Default)]
pub(super) struct GlobeDots {
    points: Vec<Vec3>,
    glyphs: Vec<Glyph>,
    priority_count: usize,
    selected: Vec<Representation>,
    view: Option<GlobeView>,
}

impl GlobeDots {
    pub(super) fn at(age: YearsBp) -> Self {
        let mut sites: Vec<_> = historical_markers(age)
            .into_iter()
            .map(|marker| {
                let p = (geo_to_render(marker.centre).0 * EARTH_RADIUS_KM).as_vec3();
                // Deterministic ties without favouring a sweep from one side of the map.
                let bits = p.to_array().map(|v| v.to_bits() as i32);
                (
                    std::cmp::Reverse(marker.detailed),
                    std::cmp::Reverse(marker.priority),
                    hash3(bits, 0),
                    bits,
                    p,
                    marker.detailed,
                )
            })
            .collect();
        sites.sort_unstable_by_key(|&(detailed_rank, rank, tie, bits, _, _)| {
            (detailed_rank, rank, tie, bits)
        });
        // Several catalogues may attest one location. Detailed status and highest priority win.
        let mut seen = std::collections::HashSet::new();
        sites.retain(|&(_, _, _, bits, _, _)| seen.insert(bits));
        let cities =
            sites.partition_point(|&(detailed_rank, rank, ..)| detailed_rank.0 || rank.0 > 0);
        let (points, glyphs): (Vec<_>, Vec<_>) = sites
            .into_iter()
            .map(|(_, _, _, _, point, is_detailed)| {
                let dot = MarkerDot::single(point).with_accent(is_detailed);
                (point, dot.glyph)
            })
            .unzip();
        Self {
            priority_count: cities,
            selected: vec![Representation::Hidden; points.len()],
            points,
            glyphs,
            view: None,
        }
    }

    /// Landmarks in priority order, which decides when two glyphs coincide, each with its
    /// glyph.
    pub(super) fn landmarks(sites: impl Iterator<Item = (Vec3, Glyph)>) -> Self {
        let (points, glyphs): (Vec<_>, Vec<_>) = sites.unzip();
        let len = points.len();
        Self {
            priority_count: len,
            selected: vec![Representation::Hidden; len],
            points,
            glyphs,
            view: None,
        }
    }

    #[cfg(test)]
    pub(super) fn candidates(&self) -> &[Vec3] {
        &self.points
    }

    /// Rebuild when a representative appears, disappears, or changes size.
    pub(super) fn select(&mut self, view: GlobeView) -> Option<Vec<MarkerDot>> {
        if self.view == Some(view) {
            return None;
        }
        let first = self.view.replace(view).is_none();
        if self.points.is_empty() {
            return first.then(Vec::new);
        }
        // Keep the established globe spacing on oversized viewports.
        let gap = MIN_SPACING_PX.max(view.size.min_element() * 6. / 720.);
        let mut occupied = ScreenGrid::new(view.size, gap);
        let mut next = vec![Representation::Hidden; self.points.len()];
        let ordinary = self.priority_count..self.points.len();
        // Population order for cities, then the ordinary sites that survived last frame.
        let order = (0..self.priority_count)
            .chain(
                ordinary
                    .clone()
                    .filter(|&i| self.selected[i] != Representation::Hidden),
            )
            .chain(ordinary.filter(|&i| self.selected[i] == Representation::Hidden));
        for i in order {
            if let Some(pixel) = view.project(self.points[i]) {
                // A suppressed dot needs one extra pixel of clearance to reappear.
                let clearance = if first || self.selected[i] != Representation::Hidden {
                    gap
                } else {
                    gap + 1.
                };
                let owner = occupied.representative(i, pixel, clearance);
                next[owner] = if owner == i {
                    Representation::Single
                } else {
                    Representation::Group
                };
            }
        }
        if !first && next == self.selected {
            return None;
        }
        self.selected = next;
        let mut dots: Vec<_> = self
            .points
            .iter()
            .zip(&self.glyphs)
            .zip(&self.selected)
            .filter_map(|((&centre, &glyph), &kind)| match kind {
                Representation::Hidden => None,
                Representation::Single => Some(MarkerDot::single(centre).with_glyph(glyph)),
                Representation::Group => Some(MarkerDot::group(centre).with_glyph(glyph)),
            })
            .collect();
        // The spades, much the largest, are drawn over their neighbours.
        dots.sort_by_key(|dot| dot.glyph == Glyph::Spade);
        Some(dots)
    }
}

// A cell's diagonal is smaller than the minimum separation, so each holds at most one
// selected centre. Two cells of padding cover the distance check at the viewport edges.
struct ScreenGrid {
    cell: f32,
    stride: usize,
    centres: Vec<Option<(Vec2, usize)>>,
}

impl ScreenGrid {
    fn new(size: Vec2, gap: f32) -> Self {
        let cell = gap * 0.7;
        let stride = (size.x / cell) as usize + 5;
        let rows = (size.y / cell) as usize + 5;
        Self {
            cell,
            stride,
            centres: vec![None; stride * rows],
        }
    }

    /// A hidden site belongs to one already-selected neighbour, even if more than one
    /// lies within clearance. Break exact distance ties in catalogue priority order.
    fn representative(&mut self, index: usize, p: Vec2, clearance: f32) -> usize {
        let x = (p.x / self.cell) as usize + 2;
        let y = (p.y / self.cell) as usize + 2;
        let mut owner = index;
        let mut nearest_sq = clearance * clearance;
        let reach = (clearance / self.cell).ceil() as usize;
        for row in y - reach..=y + reach {
            let start = row * self.stride + x - reach;
            for &(q, candidate) in self.centres[start..=start + 2 * reach].iter().flatten() {
                let distance_sq = p.distance_squared(q);
                if distance_sq < nearest_sq
                    || (owner != index && distance_sq == nearest_sq && candidate < owner)
                {
                    owner = candidate;
                    nearest_sq = distance_sq;
                }
            }
        }
        if owner == index {
            self.centres[y * self.stride + x] = Some((p, index));
        }
        owner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(scale: f32) -> GlobeView {
        GlobeView {
            eye: Vec3::Z * 100.,
            clip_from_world: Mat4::from_scale(Vec3::new(scale, scale, 1.)),
            size: Vec2::splat(200.),
        }
    }

    #[test]
    fn cities_keep_their_location_and_suppressed_neighbours_return_on_descent() {
        let city = Vec3::Z;
        let neighbour = Vec3::new(0.075, 0., 1.);
        let coastal = Vec3::new(0.4, 0., 1.);
        let mut dots = GlobeDots {
            points: vec![city, neighbour, coastal, -Vec3::Z, Vec3::new(2., 0., 1.)],
            glyphs: vec![Glyph::Plain; 5],
            priority_count: 1,
            selected: vec![Representation::Hidden; 5],
            view: None,
        };
        assert_eq!(
            dots.select(view(1.)),
            Some(vec![MarkerDot::group(city), MarkerDot::single(coastal)])
        );
        assert_eq!(dots.select(view(1.)), None);
        // Only 8.25 pixels apart: defer re-entry. Above 9 pixels, show both.
        assert_eq!(dots.select(view(1.1)), None);
        assert_eq!(
            dots.select(view(1.25)),
            Some(vec![
                MarkerDot::single(city),
                MarkerDot::single(neighbour),
                MarkerDot::single(coastal)
            ])
        );
        assert_eq!(dots.select(view(1.1)), None);
        assert_eq!(
            dots.select(view(1.)),
            Some(vec![MarkerDot::group(city), MarkerDot::single(coastal)])
        );
    }

    #[test]
    fn a_visible_site_keeps_its_place_when_an_equal_priority_neighbour_enters_the_view() {
        let new = Vec3::new(-1.01, 0., 1.);
        let held = Vec3::new(-0.96, 0., 1.);
        let mut dots = GlobeDots {
            points: vec![new, held],
            glyphs: vec![Glyph::Plain; 2],
            priority_count: 0,
            selected: vec![Representation::Hidden; 2],
            view: None,
        };
        assert_eq!(dots.select(view(1.)), Some(vec![MarkerDot::single(held)]));
        let mut pan = view(1.);
        pan.clip_from_world = Mat4::from_translation(Vec3::X * 0.03);
        assert!(pan.project(new).is_some());
        assert_eq!(dots.select(pan), Some(vec![MarkerDot::group(held)]));
        assert_eq!(
            dots.selected,
            [Representation::Hidden, Representation::Group]
        );
        // A documented city entering the same view takes priority over a village.
        dots.priority_count = 1;
        assert_eq!(dots.select(view(1.)), Some(vec![MarkerDot::single(held)]));
        assert_eq!(dots.select(pan), Some(vec![MarkerDot::group(new)]));
    }

    #[test]
    fn detailed_cities_preserve_their_flag_on_single_and_group_dots() {
        let suzhou = Vec3::Z;
        let neighbour = Vec3::new(0.05, 0., 1.);
        let mut dots = GlobeDots {
            points: vec![suzhou, neighbour],
            glyphs: vec![Glyph::Accent, Glyph::Plain],
            priority_count: 2,
            selected: vec![Representation::Hidden; 2],
            view: None,
        };
        assert_eq!(
            dots.select(view(1.)),
            Some(vec![MarkerDot::group(suzhou).with_accent(true)])
        );
        assert_eq!(
            dots.select(view(2.)),
            Some(vec![
                MarkerDot::single(suzhou).with_accent(true),
                MarkerDot::single(neighbour),
            ])
        );
    }

    #[test]
    fn a_spade_is_drawn_over_the_stars_beside_it() {
        let mine = Vec3::Z;
        let star = Vec3::new(0.2, 0., 1.);
        let sites = [(mine, Glyph::Spade), (star, Glyph::Plain)];
        let mut dots = GlobeDots::landmarks(sites.into_iter());
        assert_eq!(
            dots.select(view(1.)),
            Some(vec![
                MarkerDot::single(star),
                MarkerDot::single(mine).with_glyph(Glyph::Spade),
            ])
        );
    }

    #[test]
    fn spacing_checks_actual_distances_across_bin_boundaries_and_viewport_edges() {
        let mut grid = ScreenGrid::new(Vec2::splat(200.), 8.);
        assert_eq!(grid.representative(0, Vec2::ZERO, 9.), 0);
        assert_eq!(grid.representative(1, Vec2::splat(5.6), 8.), 0);
        assert_eq!(grid.representative(2, Vec2::new(8., 0.), 8.), 2);
        assert_eq!(grid.representative(3, Vec2::new(6., 0.), 8.), 2);
        assert_eq!(grid.representative(4, Vec2::splat(200.), 9.), 4);
    }
}
