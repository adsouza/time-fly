//! Selected runs of rimstone, travertine and silica pools. Local model metres,
//! dry-season colours and drops are illustrative. See each catalogue entry for
//! the footprint and sources. A row has one water level across all its basins.
use super::models::{Lod, Model};
use super::parts::face;
use super::watercourse::{End, Reach, SPRAY, vent};
use crate::geometry::bathers::Fashion;
use crate::prelude::*;
use timefly_landmarks_kit::bathing::{Bath, Water};

type Tint = [u8; 3];
// Along, centre across, half-width, water height, basins to next section.
// The last section closes the toe of the deposit.
type Section = (f32, f32, f32, f32, usize);

struct Run {
    rows: &'static [Section],
    inlet: Reach,
    outlet: Reach,
    water: [Tint; 7],
    rim: Tint,
    bank: Tint,
    falls: bool,
    fan: f32,
}

fn site(id: &str) -> Option<Run> {
    Some(match id {
        "millpu" => Run {
            inlet: Reach::new(
                End::Karst,
                Some(0),
                &[
                    [-187., 1., 3.5, 10.3],
                    [-196., -3., 5., 10.8],
                    [-201., -4., 3.8, 16.],
                    [-207., -1., 4.5, 16.5],
                    [-212., 1., 3., 22.],
                    [-218., 1., 5., 22.3],
                    [-225., -2., 9., 22.3],
                    [-230., -4., 8., 22.3],
                    [-234., -2., 5., 22.3],
                    [-239., -1., 4., 22.3],
                ],
            ),
            outlet: Reach::new(
                End::Outlet,
                Some(0),
                &[
                    [187., 2., 3.1, 0.7],
                    [196., -2., 4., 0.61],
                    [208., -3., 3.2, 0.5],
                    [216., 1., 3.9, 0.46],
                    [227., 8., 3.2, 0.41],
                    [235., 10., 4.6, 0.35],
                    [245., 5., 3.7, 0.29],
                    [252., -2., 3., 0.24],
                    [257., -8., 1.2, 0.19],
                ],
            ),
            rows: &[
                (-178., 2., 4., 9.9, 1),
                (-166., 4., 7., 9.6, 1),
                (-148., 3., 6., 8.8, 1),
                (-128., 2., 8., 8.2, 1),
                (-107., 1., 6., 7.9, 1),
                (-96., -2., 5., 7.2, 1),
                (-73., -4., 8., 6.9, 1),
                (-53., -3., 7., 6.6, 1),
                (-36., 0., 9., 6.1, 1),
                (-20., 3., 7., 5.7, 1),
                (-7., 5., 5., 5.0, 1),
                (11., 6., 6., 4.4, 1),
                (28., 4., 9., 4.1, 1),
                (47., 1., 7., 3.9, 1),
                (69., 0., 5., 3.6, 1),
                (90., -2., 7., 2.8, 1),
                (104., -4., 6., 2.5, 1),
                (124., -3., 9., 2.2, 1),
                (140., 0., 7., 1.8, 1),
                (157., 2., 5., 0.8, 1),
                (179., 3., 5., 0., 0),
            ],
            water: [
                [6, 100, 98],
                [6, 130, 120],
                [12, 160, 141],
                [35, 185, 163],
                [78, 202, 178],
                [129, 219, 191],
                [183, 227, 203],
            ],
            rim: [224, 221, 190],
            bank: [147, 134, 104],
            falls: true,
            fan: 1.4,
        },
        "huanglong" => Run {
            inlet: Reach::new(
                End::Spring,
                Some(1),
                &[
                    [-91., 7., 3., 14.6],
                    [-98., 5., 2., 15.1],
                    [-101., 5., 5., 15.4],
                    [-104., 4., 8., 15.4],
                    [-108., 6., 9., 15.4],
                    [-111., 7., 6., 15.4],
                    [-113., 7., 3., 15.4],
                ],
            ),
            outlet: Reach::new(
                End::Outlet,
                Some(0),
                &[
                    [94., -3., 4., 0.81],
                    [100., -1., 3., 0.63],
                    [106., 4., 3., 0.52],
                    [113., 6., 5., 0.41],
                    [120., 3., 3., 0.32],
                    [124., -2., 1., 0.22],
                ],
            ),
            rows: &[
                (-82., 0., 14., 14., 2),
                (-73., -6., 25., 13.4, 4),
                (-64., -4., 32., 13., 5),
                (-50., 3., 39., 12., 7),
                (-39., 4., 48., 11.4, 9),
                (-26., 0., 55., 10., 8),
                (-15., 3., 49., 9.3, 8),
                (-6., 1., 53., 8.8, 10),
                (5., -4., 57., 8., 8),
                (15., -6., 53., 7., 10),
                (28., -4., 45., 6.2, 7),
                (38., 0., 48., 5., 9),
                (48., 5., 42., 4., 6),
                (57., 8., 32., 3.3, 5),
                (70., 5., 23., 2., 4),
                (78., 3., 12., 1., 2),
                (84., 2., 10., 0., 0),
            ],
            water: [
                [17, 91, 128],
                [18, 136, 167],
                [23, 162, 184],
                [62, 187, 184],
                [106, 197, 166],
                [163, 207, 143],
                [204, 219, 160],
            ],
            rim: [231, 198, 119],
            bank: [160, 134, 77],
            falls: false,
            fan: 3.2,
        },
        "pamukkale" => Run {
            inlet: Reach::new(
                End::Spring,
                Some(1),
                &[
                    [-96., 1., 3., 29.8],
                    [-104., 5., 2., 30.],
                    [-107., 5., 5., 30.2],
                    [-111., 5., 8., 30.2],
                    [-115., 4., 8.8, 30.2],
                    [-118., 3., 6., 30.2],
                    [-120., 4., 2., 30.2],
                ],
            ),
            outlet: Reach::new(
                End::Outlet,
                Some(2),
                &[
                    [98., 6., 3., 1.2],
                    [103., 4., 2.5, 0.86],
                    [111., -2., 4., 0.76],
                    [116., -4., 9., 0.65],
                    [121., -1., 10., 0.65],
                    [126., 3., 5., 0.65],
                ],
            ),
            rows: &[
                (-87., -12., 23., 29., 2),
                (-71., -4., 52., 27., 3),
                (-56., 4., 62., 24., 5),
                (-40., 7., 78., 22., 4),
                (-31., 0., 83., 20., 6),
                (-17., -3., 79., 18., 4),
                (-1., -11., 64., 15., 5),
                (15., -4., 73., 12., 4),
                (24., 3., 68., 9., 5),
                (40., 10., 58., 7., 3),
                (57., 7., 51., 5., 3),
                (68., 0., 44., 2., 4),
                (82., -4., 34., 0., 0),
            ],
            water: [
                [43, 148, 184],
                [73, 174, 205],
                [102, 195, 216],
                [133, 211, 227],
                [163, 224, 234],
                [190, 234, 238],
                [220, 242, 240],
            ],
            rim: [250, 248, 239],
            bank: [216, 214, 211],
            falls: false,
            fan: 8.,
        },
        "plitvice" => Run {
            inlet: Reach::new(
                End::Lake,
                None,
                &[
                    [-108., 4., 18., 29.2],
                    [-120., 1., 23., 29.2],
                    [-135., -6., 27., 29.2],
                    [-151., -9., 24., 29.2],
                    [-166., -5., 29., 29.2],
                    [-179., 1., 32., 29.2],
                    [-194., 6., 37., 29.2],
                    [-211., 7., 32., 29.2],
                    [-224., 4., 36., 29.2],
                    [-236., -4., 32., 29.2],
                    [-251., -8., 24., 29.2],
                    [-260., -9., 17., 29.2],
                    [-269., -5., 10., 29.2],
                ],
            ),
            outlet: Reach::new(
                End::Outlet,
                Some(0),
                &[
                    [98., -9., 6., 0.86],
                    [110., -6., 7., 0.74],
                    [124., 2., 7., 0.6],
                    [136., 3., 9., 0.51],
                    [147., 0., 6., 0.43],
                    [156., -7., 5., 0.36],
                    [165., -9., 4., 0.28],
                    [171., -13., 2., 0.21],
                ],
            ),
            rows: &[
                (-98., 5., 14., 29., 1),
                (-60., 0., 24., 28., 1),
                (-25., -5., 22., 26., 1),
                (-13., -4., 23., 21., 2),
                (-5., 0., 25., 18., 3),
                (5., 4., 21., 6., 2),
                (15., 1., 19., 2., 1),
                (43., -4., 16., 1., 1),
                (87., -8., 10., 0., 0),
            ],
            water: [
                [7, 76, 87],
                [7, 105, 111],
                [17, 135, 127],
                [41, 161, 137],
                [82, 177, 141],
                [131, 196, 154],
                [175, 210, 170],
            ],
            rim: [135, 155, 90],
            bank: [79, 108, 55],
            falls: true,
            fan: 3.,
        },
        "pink-terrace" => Run {
            inlet: Reach::new(
                End::Spring,
                Some(0),
                &[
                    [-63., -3., 3., 26.6],
                    [-67., -4., 6., 27.],
                    [-70., -4., 10., 27.],
                    [-75., -3., 11., 27.],
                    [-79., -4., 8., 27.],
                    [-82., -3., 4., 27.],
                ],
            ),
            outlet: Reach::new(
                End::Outlet,
                None,
                &[
                    [68., 1., 48., 0.84],
                    [75., 0., 53., 0.63],
                    [84., -3., 48., 0.63],
                    [92., -7., 39., 0.63],
                    [99., -11., 22., 0.63],
                    [102., -10., 11., 0.63],
                ],
            ),
            rows: &[
                (-56., -2., 10., 26., 1),
                (-40., -4., 18., 23., 1),
                (-30., -1., 23., 21., 2),
                (-20., 1., 28., 18., 2),
                (-7., 4., 30., 14., 3),
                (6., 1., 33., 11., 2),
                (16., 2., 38., 9., 3),
                (27., -2., 42., 6., 2),
                (39., 0., 47., 3., 3),
                (52., 2., 51., 0., 0),
            ],
            water: [
                [54, 129, 145],
                [91, 161, 175],
                [138, 190, 198],
                [176, 204, 202],
                [209, 206, 198],
                [229, 196, 179],
                [243, 189, 167],
            ],
            rim: [242, 175, 152],
            bank: [193, 122, 103],
            falls: false,
            fan: 8.,
        },
        "white-terrace" => Run {
            inlet: Reach::new(
                End::Spring,
                Some(0),
                &[
                    [-115., -2., 5., 31.6],
                    [-121., -1., 8., 31.8],
                    [-125., 1., 12., 31.8],
                    [-131., 3., 14., 31.8],
                    [-136., 4., 11., 31.8],
                    [-140., 2., 7., 31.8],
                    [-144., 1., 4., 31.8],
                ],
            ),
            outlet: Reach::new(
                End::Outlet,
                None,
                &[
                    [116., 0., 88., 0.95],
                    [125., 1., 93., 0.58],
                    [139., -2., 87., 0.58],
                    [148., -8., 71., 0.58],
                    [154., -14., 49., 0.58],
                    [159., -17., 21., 0.58],
                ],
            ),
            rows: &[
                (-107., 0., 15., 31., 1),
                (-89., -3., 26., 29., 2),
                (-69., 5., 39., 26., 3),
                (-53., 8., 47., 22., 2),
                (-40., 12., 54., 19., 3),
                (-23., 9., 63., 17., 4),
                (-4., 4., 65., 13., 3),
                (17., 0., 72., 10., 5),
                (33., -4., 68., 8., 4),
                (48., -3., 73., 6., 5),
                (67., 1., 78., 4., 4),
                (82., 1., 86., 2., 5),
                (97., 0., 90., 0., 0),
            ],
            water: [
                [43, 122, 155],
                [72, 159, 186],
                [94, 181, 198],
                [134, 201, 214],
                [155, 211, 226],
                [182, 222, 232],
                [217, 235, 240],
            ],
            rim: [246, 244, 239],
            bank: [195, 189, 175],
            falls: false,
            fan: 11.,
        },
        _ => return None,
    })
}

impl Run {
    // Each lip curves downstream. Both levels evaluate the same edge.
    fn lip(&self, i: usize, t: f32) -> Vec2 {
        let (x, centre, half, _, _) = self.rows[i];
        let phase = i as f32 * 2.3;
        let bend =
            self.fan * (1. - t * t) + 0.95 * (phase + 9. * t).sin() + 0.4 * (phase + 23. * t).cos();
        Vec2::new(x + bend, centre + half * t)
    }

    fn edge(&self, i: usize, u: f32, t: f32) -> Vec2 {
        let mut p = self.lip(i, t).lerp(self.lip(i + 1, t), u);
        p.y += (u * std::f32::consts::PI).sin()
            * (1.1 * (i as f32 + t * 4.).sin() + 0.5 * (t * 9.).cos());
        p
    }

    fn split(&self, i: usize, j: usize) -> f32 {
        let cells = self.rows[i].4;
        let shift = if j == 0 || j == cells {
            0.
        } else {
            0.28 * (i as f32 * 1.3 + j as f32 * 2.7).sin()
        };
        2. * (j as f32 + shift) / cells as f32 - 1.
    }

    // Sample each common seam once in the same coordinate system, including
    // the notches where water goes through the otherwise raised outer rim.
    fn lip_vertex(&self, row: usize, lip: usize, k: usize, width: usize) -> Vec3 {
        let (_, _, _, h, cells) = self.rows[row];
        let j = (k / width).min(cells - 1);
        let v = (k - j * width) as f32 / width as f32;
        let left = self.split(row, j);
        let t = left + (self.split(row, j + 1) - left) * v;
        let notch = |reach: &Reach| {
            let mouth = reach.mouth(cells, width);
            k > mouth.start && k < mouth.end
        };
        let wet =
            (lip == 0 && notch(&self.inlet)) || (lip + 1 == self.rows.len() && notch(&self.outlet));
        at(self.lip(lip, t), if wet { h } else { h + 0.12 })
    }

    // Different numbers of basins meet at a step. Walk both rims in order
    // so each segment of both water surfaces has a matching wall triangle.
    fn spillway(&self, m: &mut Model, i: usize, width: usize) {
        let edge = |row: usize, lip| {
            (0..=self.rows[row].4 * width)
                .map(|k| self.lip_vertex(row, lip, k, width))
                .collect::<Vec<_>>()
        };
        let top = edge(i, i + 1);
        let mut connect = |points: &[Vec3], reach: &Reach, lip: usize, out: Vec3| {
            let mouth = reach.mouth(self.rows[i].4, width);
            let foot = |p: Vec3| p.with_y(-0.5) + out * 8.;
            for (j, pair) in points.windows(2).enumerate() {
                if !mouth.contains(&j) {
                    let (a, b) = (pair[0], pair[1]);
                    face(m.part(self.bank), &[a, b, foot(b), foot(a)], out);
                }
            }
            let open = &points[mouth.start..=mouth.end];
            let (a, b) = (open[0].z, open[open.len() - 1].z);
            reach.connect(
                m,
                open,
                [
                    self.rows[lip].0,
                    a.midpoint(b),
                    (b - a) * 0.5,
                    self.rows[i].3,
                ],
                &self.water,
                self.bank,
                foot,
            );
        };
        if i == 0 {
            connect(&edge(0, 0), &self.inlet, 0, Vec3::NEG_X);
        }
        if i + 2 == self.rows.len() {
            connect(&top, &self.outlet, i + 1, Vec3::X);
            return;
        }
        let bottom = edge(i + 1, i + 1);
        let (mut a, mut b) = (0, 0);
        while a + 1 < top.len() || b + 1 < bottom.len() {
            let (p, q) = (top[a], bottom[b]);
            let r = if b + 1 == bottom.len()
                || (a + 1 < top.len() && top[a + 1].z <= bottom[b + 1].z)
            {
                a += 1;
                top[a]
            } else {
                b += 1;
                bottom[b]
            };
            let phase = 0.73 * (p.z + q.z) + i as f32;
            let tint = if self.falls && phase.sin() > -0.34 {
                if (phase * 2.3).cos() > 0. {
                    [212, 241, 228]
                } else {
                    [166, 216, 207]
                }
            } else if phase.cos() > 0. {
                self.rim
            } else {
                self.bank
            };
            face(m.part(tint), &[p, q, r], Vec3::X);
        }
    }

    // The crest follows the upstream lip at every step. Sharing the outside
    // points between adjacent tiers keeps daylight out of the rock faces.
    fn bank_profile(&self, i: usize, u: f32, side: f32, canyon: bool) -> [Vec3; 5] {
        let p = self.edge(i, u, side);
        let level = self.rows[i].3 + 0.12;
        let prev = self.rows[i.saturating_sub(1)].3 + 0.12;
        let crest = prev + u * (level - prev);
        let rock = |width, height| at(p + Vec2::Y * side * width, height);
        let ridge = (0.21 * p.x + side * 1.8).sin();
        let crag = (0.77 * p.x + 0.65 * p.y).cos();
        if canyon {
            // The ground carries the valley walls. Only the limestone edge
            // and scattered exposed rock should project above the stream.
            let bluff = (p.x * 0.066 + side * 1.7).sin();
            let peak = crest - 0.25 + 1.35 * bluff + 0.65 * ridge + 0.3 * crag;
            [
                at(p, level),
                rock(1.5 + 0.65 * crag, crest + 0.35 + 0.3 * ridge),
                rock(5.7 + 1.5 * bluff + 0.7 * ridge + 0.5 * crag, peak),
                rock(
                    13. + 2.4 * bluff + 1.4 * ridge,
                    (crest - 2.4 + bluff + ridge).max(0.),
                ),
                rock(23. + 4. * ridge + 2. * crag, -1.5),
            ]
        } else {
            [
                at(p, level),
                rock(1.7 + 0.6 * ridge, crest + 0.5 + crag * 0.4),
                rock(4. + crag, crest * 0.88 + ridge),
                rock(7. + 1.5 * ridge, crest * (0.53 + 0.1 * crag)),
                rock(11. + ridge + crag, -0.5),
            ]
        }
    }
}

fn bank_tints(id: &str, run: &Run) -> [Tint; 4] {
    let soil = match id {
        "millpu" => [94, 90, 64],
        "pamukkale" => [172, 148, 101],
        "huanglong" => [110, 115, 63],
        _ => [66, 85, 52],
    };
    let talus = std::array::from_fn(|k| run.bank[k].midpoint(soil[k]));
    [run.rim, run.bank, talus, soil]
}

pub fn blend_water(id: &str, parts: &mut [(Tint, Mesh)]) {
    if let Some(run) = site(id) {
        let mut tones = [[0; 3]; 10];
        tones[0] = vent(run.water[0]);
        tones[1..8].copy_from_slice(&run.water);
        tones[8..].copy_from_slice(&SPRAY);
        super::semuc::blend_bands(parts, &tones);
        super::semuc::blend_bands(parts, &bank_tints(id, &run));
    }
}

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

pub fn build(id: &str, lod: Lod) -> Option<Model> {
    let run = site(id)?;
    let (length, width) = match lod {
        Lod::Full => (12, 12),
        Lod::Mid => (7, 8),
        Lod::Far => (3, 4),
    };
    let canyon = id == "millpu";
    let banks = bank_tints(id, &run);
    let mut m = Model::default();
    for i in 0..run.rows.len() - 1 {
        let next = run.rows[i + 1].3;
        for j in 0..run.rows[i].4 {
            pool(&mut m, id, &run, [i, j], [length, width]);
            if id == "pamukkale" && lod == Lod::Full && !is_dry(i, j) && (i + j) % 3 != 1 {
                paddlers(&mut m, &run, [i, j]);
            }
        }
        run.spillway(&mut m, i, width);
        for side in [-1., 1.] {
            let a = run.bank_profile(i, 1., side, canyon);
            if next > 0. {
                face(
                    m.part(run.rim),
                    &[a[0], a[1], a[0].with_y(next + 0.12)],
                    Vec3::X,
                );
            }
        }
        // Join each contour to the next one down to the terrain.
        for k in 0..length {
            let (u, v) = (k as f32 / length as f32, (k + 1) as f32 / length as f32);
            for side in [-1., 1.] {
                let a = run.bank_profile(i, u, side, canyon);
                let b = run.bank_profile(i, v, side, canyon);
                if canyon && lod == Lod::Full {
                    outcrop(&mut m, a, side, banks[2]);
                }
                for (j, &tint) in banks.iter().enumerate() {
                    face(m.part(tint), &[a[j], b[j], b[j + 1], a[j + 1]], Vec3::Y);
                }
            }
        }
        scree(&mut m, &run, i, canyon);
        collide_row(&mut m, &run, i, canyon);
    }
    Some(m)
}

/// Whether a pool of Pamukkale's holds no water.
fn is_dry(i: usize, j: usize) -> bool {
    (i + 3 * j).is_multiple_of(7)
}

/// Visitors stand in the warm shallows of pool `j` of row `i` and sit on its rim.
fn paddlers(m: &mut Model, run: &Run, [i, j]: [usize; 2]) {
    let bath = Bath {
        water: Water::Soak,
        level: run.rows[i].3,
        deep: 0.4,
        since: Fashion::Seventies,
    };
    let (left, right) = (run.split(i, j), run.split(i, j + 1));
    let across = |v: f32| left + (right - left) * v;
    let ring: Vec<Vec2> = (0..4)
        .flat_map(|side| {
            (0..5).map(move |k| {
                let t = k as f32 / 5.;
                [[t, 0.], [1., t], [1. - t, 1.], [0., 1. - t]][side]
            })
        })
        .map(|[u, v]| run.edge(i, u, across(v)))
        .collect();
    bath.mill_in(&mut m.bathers, &ring, 0.8);
    bath.perch(&mut m.bathers, &ring, 0.2, 1);
}

/// Pool `j` of row `i`, its floor in `length` by `width` cells: concentric rounded contours
/// with an off-centre deep shelf, tinted by depth, the rim where it is dry or at its edge and
/// open water at the run's inlet and outlet.
fn pool(m: &mut Model, id: &str, run: &Run, [i, j]: [usize; 2], [length, width]: [usize; 2]) {
    let (_, _, _, h, cells) = run.rows[i];
    let next = run.rows[i + 1].3;
    let level = h + 0.12;
    let (left, right) = (run.split(i, j), run.split(i, j + 1));
    let phase = (i * 37 + j * 17) as f32;
    let shallow = if id == "huanglong" {
        0.25 + 2.3 * (phase * 1.31).cos()
    } else {
        0.5 + (phase * 1.31).cos()
    };
    let dry = id == "pamukkale" && is_dry(i, j);
    let across = |v: f32| left + (right - left) * v;
    let surface = |u: f32, k: usize| {
        if u == 0. || u == 1. {
            return run.lip_vertex(i, i + u as usize, j * width + k, width);
        }
        let v = k as f32 / width as f32;
        let r = (2. * u - 1.).abs().max((2. * v - 1.).abs());
        let a = (2. * u - 1.) * (1. - 0.22 * (2. * v - 1.).powi(2) * (1. - r));
        let b = (2. * v - 1.) * (1. - 0.22 * (2. * u - 1.).powi(2) * (1. - r));
        let t = (b + 1.) * 0.5 + 0.11 * (1. - r) * (phase + 2. * a).sin();
        let p = run.edge(i, (a + 1.) * 0.5, across(t));
        at(p, if r >= 0.999 { level } else { h })
    };
    for a in 0..length {
        let u = a as f32 / length as f32;
        let u1 = (a + 1) as f32 / length as f32;
        for b in 0..width {
            let v = b as f32 / width as f32;
            let v1 = (b + 1) as f32 / width as f32;
            let dx = u + u1 - 1.;
            let dz = v + v1 - 1.;
            let radius = (dx.powi(4) + dz.powi(4)).sqrt().sqrt();
            let depth =
                (shallow + 6.2 * radius + 0.38 * (phase + dx * 4. + dz * 5.).sin()).clamp(0., 6.);
            let k = j * width + b;
            let open = (i == 0 && a == 0 && run.inlet.mouth(cells, width).contains(&k))
                || (next == 0. && a + 1 == length && run.outlet.mouth(cells, width).contains(&k));
            let tint = if open {
                run.water[3]
            } else if dry || radius > 0.9 {
                run.rim
            } else {
                run.water[depth as usize]
            };
            face(
                m.part(tint),
                &[
                    surface(u, b),
                    surface(u, b + 1),
                    surface(u1, b + 1),
                    surface(u1, b),
                ],
                Vec3::Y,
            );
        }
    }
}

/// A low outcrop anchored in the exposed shelf of bank profile `a`, breaking up the gorge's
/// two long edges.
fn outcrop(m: &mut Model, a: [Vec3; 5], side: f32, rock: Tint) {
    let phase = a[1].x * 3.7 + side * 5.3;
    if phase.sin() > 0.35 {
        let p = a[1].lerp(a[2], 0.5 + 0.4 * phase.cos());
        let r = 0.95 + 0.72 * (phase * 2.2).cos();
        super::parts::lathe(
            m.part(if phase.cos() > 0. {
                rock
            } else {
                [181, 166, 135]
            }),
            p.xz(),
            &[
                (r, p.y - 1.6),
                (r * 0.86, p.y + 0.18),
                (r * 0.33, p.y + r * 0.7 + 0.1),
            ],
            5,
            phase,
        );
    }
}

/// Caps the exposed ends of the banks with a short scree slope at the first and last rows.
fn scree(m: &mut Model, run: &Run, i: usize, canyon: bool) {
    for (row, u, out) in [(0, 0., Vec3::NEG_X), (run.rows.len() - 2, 1., Vec3::X)] {
        if i != row {
            continue;
        }
        for side in [-1., 1.] {
            let profile = run.bank_profile(i, u, side, canyon);
            let foot = |p: Vec3| p.with_y(-0.5) + out * 8.;
            for pair in profile.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                face(m.part(run.bank), &[a, b, foot(b), foot(a)], out);
            }
        }
    }
}

/// Row `i`'s collision strips, sampled independently of visual detail: the banks either side
/// and the pools between.
fn collide_row(m: &mut Model, run: &Run, i: usize, canyon: bool) {
    let (x, _, _, h, _) = run.rows[i];
    let end = run.rows[i + 1].0;
    let level = h + 0.12;
    for k in 0..4 {
        let u = (k as f32 + 0.5) / 4.;
        for side in [-1., 1.] {
            let bank = run.bank_profile(i, u, side, canyon);
            for j in [0, 2] {
                let (a, b) = (bank[j], bank[j + 2]);
                let height = ((a.y + 2. * bank[j + 1].y + b.y) * 0.25).max(0.1);
                m.collide(
                    Vec3::new(a.x, height * 0.5, (a.z + b.z) * 0.5),
                    Vec3::new((end - x) * 0.25, height, (a.z - b.z).abs()),
                );
            }
        }
        let lo = run.edge(i, u, -1.).y;
        let hi = run.edge(i, u, 1.).y;
        m.collide(
            Vec3::new(x + (end - x) * u, level * 0.5, (lo + hi) * 0.5),
            Vec3::new((end - x) * 0.25, level, hi - lo),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        landmarks::{standing_at, table::shipped},
    };

    #[test]
    fn valleys_rise_beside_the_pools_without_covering_the_water() {
        use bevy_mesh::VertexAttributeValues;
        use timefly_core::{
            geo::{geo_to_render, latlon_to_geo},
            landmarks::for_region_in,
            region::grid::{Field, RegionGrid, RegionSpec},
            terrain::blended_height_m,
            works::{Work, Works, analytic_pads, grade, texel_wet},
        };
        let table = shipped();
        for e in table
            .entries
            .iter()
            .filter(|e| e.stages[0].model() == "terraced_water")
        {
            let [lat, lon] = e.anchor;
            let spec = RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(1850),
                7,
            );
            let p = for_region_in(table, &spec)
                .into_iter()
                .find(|p| p.entry.id == e.id)
                .unwrap();
            let field = || Field::dry(65, 16384., vec![500.; 65 * 65], vec![[0; 4]; 65 * 65]);
            let mut grid = RegionGrid {
                spec,
                inner: field(),
                apron: field(),
                boulders: vec![],
            };
            let works = Works::of([Work::Landmark(p.clone())]);
            assert!(analytic_pads(&grid.inner, &works, &[], &|_, _| true).is_empty());
            grade(&mut grid, &texel_wet);
            let base = grid
                .ground_features()
                .iter()
                .find(|g| {
                    g.centre == p.centre.as_vec2().to_array()
                        && matches!(
                            g.shape,
                            timefly_core::region::ground_feature::GroundShape::Bank { .. }
                        )
                })
                .map(|g| f64::from(g.elevation_m) - crate::EMBED_M)
                .expect("bank ground feature");
            let ground = |x: f32, z: f32| {
                let q = p.point(x as f64, z as f64);
                blended_height_m(&grid, q.x, q.y) - base as f32
            };
            let run = site(&e.id).unwrap();
            let upstream = run.rows[0].0;
            let downstream = run.rows.last().unwrap().0;
            assert!(
                ground(upstream, 0.) > ground(downstream, 0.) + 4.,
                "{}",
                e.id
            );
            if e.id == "millpu" {
                for side in [-1., 1.] {
                    assert!(ground(0., 72. * side) > ground(0., 0.) + 20.);
                }
            }
            // Compare the actual rendered vertices, including the widest edges
            // and the lowest basin, with the CPU copy of the terrain shader.
            let model = crate::models::compact(build(&e.id, Lod::Full).unwrap()).unwrap();
            for (tint, mesh) in model.meshes() {
                if !run.water.contains(&tint)
                    && tint != vent(run.water[0])
                    && !SPRAY.contains(&tint)
                {
                    continue;
                }
                let Some(VertexAttributeValues::Float32x3(vertices)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("missing vertices")
                };
                for &[x, y, z] in vertices {
                    assert!(ground(x, z) < y, "{} at {x}, {z}", e.id);
                }
            }
        }
    }

    #[test]
    fn terraced_water_has_dated_levels_and_consistent_flight_floors() {
        let mut count = 0;
        for e in shipped()
            .entries
            .iter()
            .filter(|e| e.stages[0].model() == "terraced_water")
        {
            count += 1;
            let past = standing_at(e, YearsBp::of_year(1885)).unwrap();
            let lost = matches!(e.id.as_str(), "pink-terrace" | "white-terrace");
            for year in [1886, 2026] {
                assert_eq!(
                    standing_at(e, YearsBp::of_year(year)).is_none(),
                    lost,
                    "{}",
                    e.id
                );
            }
            let run = site(&e.id).unwrap();
            assert!(
                run.rows
                    .windows(2)
                    .all(|w| w[0].0 < w[1].0 && w[0].3 > w[1].3)
            );
            let mut last = 0;
            let mut floors = None;
            for lod in [Lod::Far, Lod::Mid, Lod::Full] {
                let m = match &past.params {
                    timefly_core::landmarks::params::Params::TerracedWater(p) => {
                        build(&p.site, lod).and_then(crate::models::compact)
                    }
                    other => panic!("unexpected params: {other:?}"),
                }
                .unwrap();
                assert_eq!(
                    m.colliders.len(),
                    (run.rows.len() - 1) * 4 * 5
                        + run.inlet.collider_count()
                        + run.outlet.collider_count()
                );
                assert!(m.colliders.iter().all(|c| c.half.cmpgt(Vec3::ZERO).all()));
                assert_eq!(
                    &m.colliders,
                    floors.get_or_insert_with(|| m.colliders.clone())
                );
                let mut parts = m.meshes();
                run.inlet
                    .assert_connected(&parts, &run.water, run.rows[0].3, true);
                run.outlet.assert_connected(
                    &parts,
                    &run.water,
                    run.rows[run.rows.len() - 2].3,
                    false,
                );
                blend_water(&e.id, &mut parts);
                if e.id == "millpu" && lod == Lod::Full {
                    for foam in SPRAY {
                        assert!(parts.iter().any(|(tint, mesh)| *tint == foam
                            && mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR)));
                    }
                }
                assert!(
                    parts
                        .iter()
                        .any(|(_, mesh)| mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR))
                );
                let n = m.triangles().count();
                assert!(n > last && n < 40000, "{} {lod:?} {n}", e.id);
                last = n;
                let [l, w] = e.footprint.rect;
                assert!(
                    m.triangles().flatten().all(|v| v.is_finite()
                        && v.x.abs() < l as f32 / 2.
                        && v.z.abs() < w as f32 / 2.),
                    "{}",
                    e.id
                );
            }
        }
        assert_eq!(count, 6);
    }

    #[test]
    fn visitors_paddle_at_pamukkale_alone() {
        let count = |id| build(id, Lod::Full).unwrap().bathers.len();
        let there = count("pamukkale");
        assert!((15..90).contains(&there), "{there} bathers");
        for id in [
            "millpu",
            "huanglong",
            "plitvice",
            "pink-terrace",
            "white-terrace",
        ] {
            assert_eq!(count(id), 0, "{id}");
        }
    }
}
