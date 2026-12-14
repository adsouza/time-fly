//! Corrections in metres in each deck's frame. Only move stations on an
//! existing, active route. Keep the surveyed grade beyond the abutments.
use super::*;
use timefly_core::deep_time::CalendarYear;

fn blend(raw: f64, fitted: f64, t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    fitted + (raw - fitted) * t * t * (3. - 2. * t)
}

// The raw curves diverge from the straight approaches before they reach
// the bank. Ease back onto them outside the deck instead of jumping from
// the last fitted panel to a point tens of metres to one side.
fn lateral(id: &str, x: f64, z: f64, heading: f64, modern: bool, tram: bool) -> Option<f64> {
    let side = heading.signum();
    match id {
        "williamsburg-bridge" if modern && (950. ..1410.).contains(&x) && heading.abs() > 0.8 => {
            let curve = ((x - 980.) * 0.46).clamp(0., 85.);
            ((z - curve).abs() < 18.).then(|| blend(z, 2.2 * side, (x - 1113.) / 297.))
        }
        "hell-gate-bridge" if (-610. ..-195.).contains(&x) && heading.abs() > 0.58 => {
            // Preserve the separation of the three parallel tracks.
            let offset = z + 0.00105 * (x + 195.).powi(2);
            (offset.abs() < 38.).then(|| blend(z, offset.clamp(-6., 6.), (-450. - x) / 160.))
        }
        "sydney-harbour-bridge" if (-790. ..850.).contains(&x) && heading.abs() > 0.56 => {
            // The modern survey simplifies the full harbour curve to two
            // long chords. The dated railway and former tramway follow
            // separate arcs, on opposite sides of the carriageway.
            let curve = if modern {
                -159. - 0.18 * x.clamp(-640., 760.) - (x - 760.).max(0.)
            } else {
                let bend = (x - 355.).max(0.);
                (if tram { 13. } else { -13. }) - (0.002 * bend * bend).min(bend - 120.).max(0.)
            };
            let lane = if tram { 19. } else { -19. };
            let run = if x < 0. { 215.5 } else { 275.5 };
            // A separate tram bends across the southern approach at
            // x = -523 m. Only the two long shore chords use the deck.
            let tolerance = if modern {
                34.
            } else if x < 350. {
                9.
            } else {
                51.
            };
            ((z - curve).abs() < tolerance)
                .then(|| blend(z, lane - 2. * side, (x.abs() - 574.5) / run))
        }
        "crossing-oresund" if (-3750. ..-3540.).contains(&x) && heading.abs() > 0.8 => {
            let track = -313.29 + 0.177 * (x + 3540.) + 2.2 * side;
            ((z - track).abs() < 95.).then(|| blend(z, track, (-3540. - x) / 210.))
        }
        _ => None,
    }
}

// Match both ends of an overlapping pair at one station on its own
// carriageway. Windows describe the *terminal vertices* in the shipped
// survey, not a tolerance for joining arbitrary tracks near a bridge.
fn seam(id: &str, x: f64, z: f64, direction: f64, modern: bool) -> Option<DVec2> {
    if direction.abs() < 0.95 {
        return None;
    }
    let side = direction.signum();
    match id {
        "crossing-oresund" if modern => {
            let station = if (x + 3530.).abs() < 1. && (z + 361.5).abs() < 1. && side > 0. {
                -3530.
            } else if ((x + 738.).abs() < 7. || (x + 1187.).abs() < 7.) && z.abs() < 30. {
                -950.
            } else if ((x - 240.).abs() < 2. || (x - 426.).abs() < 2.) && (z - 21.).abs() < 7. {
                335.
            } else {
                return None;
            };
            let road = crate::landmarks::oresund_road(station);
            Some(DVec2::new(station as f64, f64::from(road.z) + 2.2 * side))
        }
        "forth-bridge" if !modern && (x + 786.).abs() < 1. && (z + 4.5).abs() < 1. && side > 0. => {
            Some(DVec2::new(-786., -4.5))
        }
        _ => None,
    }
}

pub(super) fn join(
    crossings: &[RailCrossing],
    center: DVec2,
    a: DVec2,
    b: DVec2,
    modern: bool,
) -> [DVec2; 2] {
    let mut ends = [a, b];
    for crossing in crossings {
        let p = &crossing.site;
        if !matches!(p.entry.id.as_str(), "forth-bridge" | "crossing-oresund") {
            continue;
        }
        let direction = (b - a).normalize_or_zero().dot(p.axis);
        for end in &mut ends {
            let local = *end + center - p.centre;
            if let Some(q) = seam(
                &p.entry.id,
                local.dot(p.axis),
                local.dot(p.axis.perp()),
                direction,
                modern,
            ) {
                *end = p.point(q.x, q.y) - center;
            }
        }
    }
    ends
}

impl RailCrossing {
    pub(super) fn nearby(&self, a: DVec2, b: DVec2, year: CalendarYear, tram: bool) -> bool {
        let p = &self.site;
        let delta = b - a;
        let t = (p.centre - a).dot(delta) / delta.length_squared();
        let sydney = p.entry.id == "sydney-harbour-bridge";
        (!tram
            || p.entry.id == "crossing-erasmus"
            || (p.entry.id == "crossing-dom-luis" && (1908..1959).contains(&year))
            || (sydney && year < 1958))
            && (a + delta * t.clamp(0., 1.)).distance(p.centre)
                <= p.half.length() + if sydney { 400. } else { 300. }
    }

    // Fitted stations use the deck height on the span and keep the normal
    // terrain or viaduct profile during the lateral transition on land.
    pub(super) fn fit(
        &self,
        p: DVec2,
        unit: DVec2,
        year: CalendarYear,
        tram: bool,
    ) -> Option<(DVec2, Option<f32>)> {
        let site = &self.site;
        let local = p - site.centre;
        let x = local.dot(site.axis);
        let z = local.dot(site.axis.perp());
        let heading = site.axis.dot(unit);
        let ground = site.entry.ground.height_m? as f32;
        let id = site.entry.id.as_str();
        let adjusted = lateral(id, x, z, heading, year == PRESENT_YEAR_CE, tram);
        let rail = if id == "sydney-harbour-bridge" {
            (x.abs() <= 574.5).then_some((adjusted?, 0.))
        } else {
            crossing_track(id, x, adjusted.unwrap_or(z), heading)
        };
        if let Some((z, h)) = rail {
            let height = self.road.as_ref().map_or(h, |f| f(x as f32));
            Some((site.point(x, z), Some(ground + height)))
        } else {
            Some((site.point(x, adjusted?), None))
        }
    }
}

impl RailClearance {
    // Reserve the same curve as the mesh and trains. Otherwise generated
    // buildings and trees can obstruct the realigned approach while the
    // old, straight survey chord leaves an empty strip across the city.
    pub(super) fn reserve_track(
        &mut self,
        crossings: &[RailCrossing],
        a: DVec2,
        b: DVec2,
        year: CalendarYear,
        tram: bool,
        surveyed: bool,
    ) {
        let mut nearby = crossings
            .iter()
            .filter(|c| c.nearby(a, b, year, tram))
            .peekable();
        if nearby.peek().is_none() {
            self.add(a, b, surveyed);
            return;
        }
        // Dated lines lack a modern structure code. A track beside a
        // modelled crossing still needs the bank clear beyond the curve.
        let surveyed = surveyed || year != PRESENT_YEAR_CE;
        let unit = (b - a).normalize();
        let sections = (a.distance(b) / 10.).ceil().max(1.) as usize;
        let point = |i| {
            let p = a.lerp(b, i as f64 / sections as f64);
            nearby
                .clone()
                .find_map(|c| c.fit(p, unit, year, tram))
                .map_or((p, false), |(q, _)| (q, true))
        };
        let mut from = point(0);
        for i in 1..=sections {
            let to = point(i);
            // Keep the ordinary bin spacing along unmodified track.
            if to.1 && !from.1 && i > 1 {
                let prev = a.lerp(b, (i - 1) as f64 / sections as f64);
                if prev != from.0 {
                    self.add(from.0, prev, surveyed);
                }
                from.0 = prev;
            }
            if from.1 || to.1 || i == sections {
                self.add(from.0, to.0, surveyed || from.1 || to.1);
                from = to;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_buildings_clear_the_fitted_sydney_track_instead_of_the_raw_chord() {
        use timefly_core::{
            geo::{geo_to_render, latlon_to_geo},
            landmarks,
            region::grid::RegionSpec,
        };
        let table = landmarks::table::shipped();
        let id = "sydney-harbour-bridge";
        let [lat, lon] = table.entries.iter().find(|e| e.id == id).unwrap().anchor;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(2026),
            1,
        );
        let site = landmarks::for_region_in(table, &spec)
            .into_iter()
            .find(|p| p.entry.id == id)
            .unwrap();
        let block = |z| timefly_core::settlement::OrientedRect {
            centre: site.point(570., z).to_array(),
            half: [2., 2.],
            yaw: 0.,
        };
        let (lane, old) = (block(-21.), block(-262.));
        let a = site.point(-638., -49.);
        let b = site.point(603., -273.);
        assert!(carries_tracks(&site));
        let mut field = RailClearance::default();
        let spans = [RailCrossing { site, road: None }];
        field.reserve_track(&spans, a, b, CalendarYear(2026), false, true);
        assert!(field.overlaps_building(&lane));
        assert!(!field.overlaps_building(&old));

        let site = &spans[0].site;
        let mut dated = RailClearance::default();
        dated.reserve_track(
            &spans,
            site.point(-824., -14.),
            site.point(-312., -12.),
            CalendarYear(1932),
            false,
            false,
        );
        assert!(
            dated.overlaps_building(&timefly_core::settlement::OrientedRect {
                centre: site.point(-810., -14.).to_array(),
                half: [2., 2.],
                yaw: 0.
            })
        );
    }

    #[test]
    fn curves_follow_their_own_approach_and_rejoin_the_survey() {
        let at = |id, x, z| lateral(id, x, z, 0.89, true, false);
        assert_eq!(at("williamsburg-bridge", 1113., 63.), Some(2.2));
        assert_eq!(at("williamsburg-bridge", 1113., -60.), None);
        assert!(at("williamsburg-bridge", 1409., 98.).unwrap() > 97.9);
        assert!(at("hell-gate-bridge", -450., -69.).unwrap().abs() <= 6.);
        assert_eq!(at("hell-gate-bridge", -450., 60.), None);
        let at = |x, z, modern, tram| lateral("sydney-harbour-bridge", x, z, 0.9, modern, tram);
        assert_eq!(at(0., -160., true, false), Some(-21.));
        assert_eq!(at(560., -98., false, false), Some(-21.));
        assert_eq!(at(560., -69., false, true), Some(17.));
        assert_eq!(at(0., -160., false, false), None);
        assert_eq!(at(0., 0., true, false), None);
        assert_eq!(at(-523., 25.8, false, true), None);
        assert_eq!(at(-523., 8., false, true), Some(17.));
    }

    #[test]
    fn overlapping_survey_rows_meet_on_the_same_track_only() {
        let at = |x, z, direction| seam("crossing-oresund", x, z, direction, true).unwrap();
        assert_eq!(at(-743., -1., 1.), at(-1192., -21., 1.));
        assert_eq!(at(425., 22., -1.), at(240., 17., -1.));
        assert_ne!(at(425., 22., -1.), at(426., 26., 1.));
        assert!(seam("crossing-oresund", 425., 22., -1., false).is_none());
        assert!(seam("crossing-oresund", 425., 22., 0., true).is_none());
        assert!(seam("forth-bridge", -786., -4., 1., false).is_some());
    }
}
