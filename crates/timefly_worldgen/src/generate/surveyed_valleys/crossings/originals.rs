//! Local corrections for fixed-height spans in the original catalogue.
//! Distances are in each model's frame, heights relative to its waterline.
//! Keep city edits within the quays. In particular, do not replace the
//! historical harbour masks with present-day elevation surveys.
use super::{GroundFeature, Placed, Site};
use timefly_core::landmarks::params::Params;

pub(super) fn fitted(p: &Placed) -> bool {
    p.entry.category == "bridges"
        || matches!(
            p.entry.id.as_str(),
            "ponte-vecchio"
                | "pont-du-gard"
                | "millau-viaduct"
                | "forth-bridge"
                | "queensboro-bridge"
                | "hell-gate-bridge"
                | "golden-gate-bridge"
                | "mont-saint-michel-causeway"
        )
}

impl Site<'_> {
    // Keep a short level seat across the entire width of the deck. The road
    // meets the surface at the outer end, with the last girder embedded.
    fn landing(&mut self, x: f64, z: f64, height: f64, width: f64, blend: f32) {
        let outer = x + 12. * x.signum();
        self.bank(
            [x.min(outer) - 2., x.max(outer) + 2.],
            [z - width, z + width],
            height - 0.1,
            blend,
        );
    }

    // Small urban waterways fall between region samples. Continue the channel
    // past the footprint so the model does not sit in an isolated pool.
    fn quay(&mut self, half: f64, height: f64, water: f64, run: f64) {
        let reach = (self.p.half.y + 10.).max(20.);
        self.channel(
            [-half, half],
            [2. * water, half - water - 1.],
            2. * reach,
            height - 0.1,
        );
        // Keep the rounded continuation inside both abutments.
        let slope = (water * 0.2).clamp(3., 21.).min(half - water - 1.);
        self.bed(&[[0., -run], [0., run]], water as f32, slope as f32);
    }

    pub(super) fn original(&mut self, name: &str) {
        let _ =
            self.original_part_1(name) || self.original_part_2(name) || self.original_part_3(name);
    }

    fn original_part_1(&mut self, name: &str) -> bool {
        match name {
            "queensboro-bridge" => {
                // Roosevelt Island separates the two cantilever spans.
                self.bank([-305., -202.], [-176., 176.], 3., 40.);
                for x in [-500., -20.] {
                    self.course(&[[x, -155.], [x, 155.]], 125.);
                }
            }
            "mont-saint-michel-causeway" => {
                // The straight causeway met the mount farther south than
                // the replacement jetty. Seat each end of the active course.
                if let Params::Causeway(c) = &self.p.stage.params
                    && let [first, .., last] = c.course_m.as_slice()
                {
                    for (point, width, blend) in [(first, 10., 18.), (last, 20., 50.)] {
                        let [x, z, h] = point.map(f64::from);
                        self.landing(x, z, h, width, blend);
                    }
                }
            }
            "golden-gate-bridge" => {
                // Restore the Fort Point approach on the south shore. The
                // Presidio road was descending into the bay at its last pier.
                self.bank([-1440., -1330.], [-30., 30.], 47., 45.);
                self.bank([1318., 1440.], [-53., 53.], 53., 129.);
            }
            "hell-gate-bridge" => self.course(&[[0., -160.], [0., 160.]], 109.),
            "ponte-vecchio" => {
                // The earlier timber deck sits 40 cm below the stone street.
                let timber = matches!(&self.p.stage.params, Params::PonteVecchio(p) if p.timber);
                let quay = if timber { 7.7 } else { 8.1 };
                self.bank([-58., -48.], [-12., 12.], quay, 8.);
                self.bank([48., 123.], [-12., 12.], quay, 8.);
                // The northern street reaches the mapped network beyond
                // the steep edge of the coarse Arno cut.
                self.bank([116., 205.], [-19., 19.], 8.2, 66.);
            }
            "pont-du-gard" => {
                // The upper arcade projects past the piers of the middle
                // tier on both sides. Step the limestone up under its outer
                // feet, keeping the lower terrace and Gardon bed clear.
                self.bank([-110., -90.], [-12., 16.], 22., 12.);
                self.bank([38., 80.], [-12., 16.], 21.7, 12.);
                // Pads are evaluated after the Gardon gorge cuts. A bank
                // alone is cut back to the river terrace under the west piers.
                let road = self.p.stage.params.phase() == Some("road");
                let mut seat = |at, half, level, shoulder| {
                    self.records.push(GroundFeature::pad(
                        self.point(at),
                        half,
                        self.p.axis.to_angle() as f32,
                        self.base as f32 + level,
                        shoulder,
                    ));
                };
                seat([-139., 0.], [18., 5.], 41.6, 12.);
                seat([140.5, 0.], [12.5, 5.], 41.6, 12.);
                if road {
                    // The Pitot approaches turn along the lower terraces.
                    seat([-106., -31.], [9., 28.], 21.9, 8.);
                    seat([72., -31.], [9., 28.], 21.9, 8.);
                }
            }
            "millau-viaduct" => {
                // The Tarn passes between the second and third piers, far
                // from the centre of the deck. The road climbs to the south.
                // The valley survey puts the Tarn at 340–342 m, below
                // the model origin. Give the sloping banks room to blend
                // across coarse terrain triangles visible from the viaduct.
                self.bed_at(
                    &[
                        [-960., -600.],
                        [-780., -480.],
                        [-710., -300.],
                        [-600., -100.],
                        [-570., 0.],
                        [-540., 190.],
                        [-480., 340.],
                        [-480., 640.],
                    ],
                    24.,
                    42.,
                    super::TARN_LEVEL_M,
                );
                self.bank([-1280., -1227.], [-28., 28.], 227.7, 130.);
                self.bank([1228., 1280.], [-28., 28.], 302., 130.);
                // The plateau rises through the final 86 m of the road.
                // Cut the shoulder below the girder, tapering the gap to
                // zero at the abutment without raising the valley floor.
                self.cuts.push(GroundFeature::gorge(
                    self.point([1080., 9.]),
                    self.point([1230., 0.]),
                    [self.base as f32 + 290., self.base as f32 + 302.],
                    21.,
                ));
            }
            "forth-bridge" => {
                self.landing(-1250., 0., 51., 17., 115.);
                self.landing(1250., 0., 51., 17., 115.);
                // Inchgarvie, under the middle cantilever.
                self.bank([263., 345.], [-32., 32.], 5., 44.);
            }
            "newyorkcity-george-washington-bridge" => {
                self.bank([-852., -723.], [-35., 35.], 66.9, 145.);
                self.landing(1050., 0., 40., 36., 106.);
            }
            "newyorkcity-verrazzanonarrows-bridge" => {
                self.landing(-1615., 0., 32., 35., 105.);
                self.landing(1615., 0., 19., 35., 88.);
            }
            "sanfrancisco-san-franciscooakland-bay-bridge" => {
                self.landing(-1925., 0., 26., 22., 30.);
                // At the east portal the 6.4 m road lift brings the
                // mapped viaduct to the tunnel floor at 63 m.
                self.bank([1646., 1710.], [-18., 14.], 56.4, 25.);
                // The tunnel's own slot through Yerba Buena Island, under the
                // model's vault. The hill stands 100 m high either side.
                self.bank([1476., 1644.], [-14., 10.], 62.9, 8.);
            }
            "london-millennium-bridge" => {
                self.landing(-162.5, 0., 9.8, 8., 29.);
                self.landing(162.5, 0., 12., 8., 29.);
            }
            _ => return false,
        }
        true
    }

    fn original_part_2(&mut self, name: &str) -> bool {
        match name {
            "sandiego-san-diegocoronado-bridge" => {
                self.landing(-1110., -368., 7., 22., 50.);
                self.landing(1181., -196., 12., 22., 65.);
            }
            "philadelphia-frankford-avenue-bridge" => self.quay(23.5, 7., 14., 115.),
            "vancouver-capilano-suspension-bridge" => {
                self.channel([-69., 69.], [27., 54.], 160., 75.8);
                self.bed(
                    &[
                        [88., -365.],
                        [26., -137.],
                        [0., -53.],
                        [0., 67.],
                        [-56., 198.],
                        [-96., 348.],
                    ],
                    12.,
                    47.,
                );
            }
            "paris-pont-alexandre-iii" => self.quay(80., 10., 68., 275.),
            "paris-pont-diena" => self.quay(77.5, 9., 63., 262.),
            "paris-pont-de-bir-hakeim" => {
                // Île aux Cygnes carries the joint of the two spans.
                for x in [-59., 59.] {
                    self.channel([x - 59., x + 59.], [91., 12.], 82., 8.9);
                    self.course(&[[x, -234.], [x, 234.]], 45.);
                }
            }
            "paris-pont-des-arts" => self.quay(77.5, 9.6, 65., 142.),
            "paris-pont-neuf" => {
                // The south arm is narrower, with the square on Île de la Cité
                // between the two groups of arches.
                for (x, span) in [(-83., 36.), (57., 62.)] {
                    self.channel([x - span, x + span], [2. * span - 24., 11.], 89., 9.9);
                }
                self.bank([-49., -4.], [-20., 56.], 9.9, 10.);
                // Rejoin the two arms downstream at the Pont des Arts.
                self.course(
                    &[
                        [-44., -191.],
                        [-77., -106.],
                        [-83., -60.],
                        [-83., 62.],
                        [-130., 134.],
                        [-163., 265.],
                    ],
                    24.,
                );
                self.course(
                    &[
                        [-44., -191.],
                        [21., -147.],
                        [57., -60.],
                        [57., 62.],
                        [96., 139.],
                        [116., 265.],
                    ],
                    49.,
                );
            }
            "amsterdam-magere-brug" | "amsterdam-torensluis" => {
                let (half, water, run) = if name == "amsterdam-magere-brug" {
                    (40., 34., 132.)
                } else {
                    (20.5, 15., 124.)
                };
                self.quay(half, 4., water, run);
                // The coarse river mask extends past the abutment. Carry the
                // narrow stone quays along the canal on both sides of the deck.
                for x in [-half - 11., half + 11.] {
                    self.bank([x - 12., x + 12.], [-80., 80.], 3.9, 12.);
                }
            }
            "copenhagen-circle-bridge" => {
                // The coarse harbour mask swallows both Christianshavn
                // quays. Keep the opening between them up the canal.
                self.bank([-108., -19.], [-9., 242.], 2.9, 12.);
                self.bank([19., 154.], [-6., 242.], 2.9, 12.);
                self.bed(&[[0., -52.], [0., 245.]], 16., 3.5);
            }
            "singapore-anderson-bridge" => {
                self.quay(35., 5., 29., 67.);
                // Upstream bend past the riverfront towards Boat Quay.
                self.course(&[[0., 54.], [0., 130.], [-46., 199.], [-137., 252.]], 28.);
            }
            "singapore-esplanade-bridge" => {
                // The riverside road crosses the mouth at a skew. A full
                // width rounded cap on the upstream side would submerge
                // both Anderson Bridge abutments around the bend.
                self.channel([-142., 142.], [210., 36.], 49., 10.9);
                self.course(&[[95., 105.], [55., 66.], [0., 34.], [0., 0.]], 27.);
                self.course(&[[0., -89.], [0., -178.]], 109.);
            }
            _ => return false,
        }
        true
    }

    fn original_part_3(&mut self, name: &str) -> bool {
        match name {
            "singapore-helix-bridge" => self.quay(140., 7., 119., 104.),
            "rome-ponte-santangelo" => {
                // The river itself passes under the bridge (`lead_river_to`), aslant. Widen it to
                // the span, and narrow it again on either side.
                self.bank([-71.5, 71.5], [-20., 20.], 9.9, 60.);
                self.river(
                    &[
                        ([112., 214.], 24.),
                        ([63., 114.], 34.),
                        ([12., 28.], 44.),
                        ([-12., -28.], 30.),
                    ],
                    [-68., -76.],
                );
            }
            "detroit-ambassador-bridge" => {
                // Trace the river bend through the permanent-water samples
                // on either side. The regional field misses the whole reach.
                self.course(
                    &[
                        [-145., -1720.],
                        [-173., -1070.],
                        [-94., -600.],
                        [18., 0.],
                        [209., 585.],
                        [430., 1050.],
                        [752., 1670.],
                    ],
                    305.,
                );
                for sign in [-1., 1.] {
                    self.landing(sign * 1040., 0., 9., 16., 58.);
                }
            }
            "austin-ann-w-richards-congress-avenue-bridge" => {
                self.quay(145., 15., 118., 120.);
                // The coarse Colorado runs a second time behind the north
                // abutment, 22 m above the surveyed river. Carry the local
                // water datum across that displaced ribbon and let Congress
                // Avenue climb the remaining five metres to the street.
                self.water([181., -210.], [181., 210.], 80.);
                self.bank([145., 158.], [-19., 19.], 14.9, 92.);
                self.course(
                    &[
                        [146., -1240.],
                        [99., -650.],
                        [69., -300.],
                        [0., -110.],
                        [0., 110.],
                        [-139., 330.],
                        [-521., 600.],
                        [-776., 1050.],
                    ],
                    82.,
                );
            }
            _ => return false,
        }
        true
    }
}
