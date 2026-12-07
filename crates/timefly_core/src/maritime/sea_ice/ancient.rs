//! Broad icehouse envelopes, not local ice-sheet reconstructions. The boundaries
//! and rendering weights are approximate. See data/README.md for sources.
use super::phanda;
use crate::geo::{geo_to_latlon, render_to_geo};
use crate::region::grid::RegionGrid;
use crate::terrain::blended_height_m;
use bevy_math::DVec2;

pub struct Climate {
    edge: f64,
    retreat: f64,
    north: bool,
}

pub fn climate(ma: f64) -> Option<Climate> {
    // Width of the temperature comparison and an unresolved terminal retreat.
    // The short Hirnantian event falls inside a single PhanDA stage.
    let (width, terminal) = match ma {
        0.0..=34.0 => (1., 0.),
        260.0..=370.0 => (3., ((270. - ma) / 10.).clamp(0., 1.)),
        443.5..=445.5 => (0.3, ((444.5 - ma) / 1.).clamp(0., 1.)),
        _ => return None,
    };
    let t = phanda::temperature;
    let warming = (t(ma - width) - t(ma + width)) / 5.;
    Some(Climate {
        edge: (56. + 1.35 * (t(ma) - 12.)).clamp(54., 77.),
        retreat: warming.clamp(0., 1.).max(terminal),
        north: ma <= 2.7,
    })
}

impl Climate {
    fn polar(&self, lat: f64) -> f64 {
        if self.north { lat.abs() } else { -lat }
    }

    // Trace outward across the reconstructed ocean. Only the first land on a
    // bearing can supply bergs. Sample once per streamed patch, not per floe.
    pub fn source(&self, g: &RegionGrid, at: DVec2) -> f64 {
        let basis = g.spec.frame().basis();
        let mut best = 0_f64;
        for i in 0..48 {
            let d = DVec2::from_angle(i as f64 * std::f64::consts::TAU / 48.);
            for j in 1..=24 {
                let p = at + d * (j as f64 * 15_000.);
                if p.abs().max_element() > crate::region::APRON_SIZE_M / 2. {
                    break;
                }
                let h = blended_height_m(g, p.x, p.y);
                if h <= 0. {
                    continue;
                }
                let lat = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y))).0;
                let cold = ((self.polar(lat) - self.edge + 5. + f64::from(h.min(2000.)) / 200.)
                    / 8.)
                    .clamp(0., 1.);
                best = best.max(cold * (1. - j as f64 / 25.));
                break;
            }
        }
        best
    }

    pub fn coverage(&self, lat: f64, source: f64) -> (f64, f64) {
        let margin = self.polar(lat) - self.edge;
        let pack = (margin / 12.).clamp(0., 0.94);
        let bergs = source * ((margin + 10.) / 10.).clamp(0., 1.) * (0.025 + 0.06 * self.retreat);
        (pack, bergs)
    }
}

#[cfg(test)]
#[test]
fn polar_ice_ancient_climate() {
    for ma in [50., 100., 200., 400., 520.] {
        assert!(climate(ma).is_none());
    }
    for ma in [1., 20., 300., 360., 444.5] {
        let c = climate(ma).unwrap();
        assert!(c.coverage(-80., 0.).0 > 0.);
        assert_eq!(c.coverage(-80., 0.).1, 0.);
        assert_eq!(c.coverage(-10., 1.), (0., 0.));
        assert_eq!(c.coverage(80., 1.).1 > 0., ma <= 2.7);
    }
    assert!(
        climate(444.).unwrap().coverage(-80., 1.).1 > climate(445.).unwrap().coverage(-80., 1.).1
    );
    assert!(climate(326.).unwrap().edge < climate(290.).unwrap().edge);
}
