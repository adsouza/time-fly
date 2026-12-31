//! Power lines on pylons (Tony, 2026-12-29: "Can we add power lines strung along pylons running
//! alongside freeways and connected to the solar & wind farms as well as towns?"): every overhead
//! line of 100 kV and more that OpenStreetMap maps, pylon by pylon, and the lesser ones that end at
//! a solar or wind farm.
//!
//! They stream by area as the surveys do (`modern-power` packs; `tools/bakers/bake_power_lines.py`
//! writes them and documents the layout). A line comes in [`Run`]s of up to 32 pylons, each with
//! the places just before and after it, so that a run can be stood and strung by itself.
//!
//! **When**: about one line in two hundred has a known year. [`undated_share`] says how many of the
//! others stood by a year. © OpenStreetMap contributors (ODbL 1.0).

use bevy_math::DVec2;

use crate::deep_time::YearCe;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::FrameBasis;
use crate::region::noise::hash3;
use crate::table_read::Fault;

/// A power pack frame's payload (after its Zstandard inflate) starts with this.
pub const FRAME_MAGIC: &[u8; 3] = b"PL1";
const RUN_BYTES: usize = 16;
const ONE_SIDE: u8 = 128;
const LEAD: u8 = 1;
const SHARED: u8 = 2;
const NO_WIRE: u8 = 4;
const YARD: u8 = 8;
const SALT: u32 = 0x5059_4c4e;

/// What holds the wires up.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Pylon {
    /// A lattice tower with three arms to each side, for two circuits.
    Barrel,
    /// The same with two arms to each side, the lower one longer, as in Germany.
    Danube,
    /// A lattice tower with a wide head, its three wires side by side.
    Delta,
    /// A slim lattice tower for one circuit, with arms to either side in turn.
    Triangle,
    /// Two wooden poles with a crossbar.
    HFrame,
    /// A steel or concrete pole with three arms to each side.
    Tube,
    /// The same for one circuit.
    Pole,
    /// A V of two lattice masts, held up by guys.
    Guyed,
}

impl Pylon {
    /// In the order of the bake's `KINDS`.
    pub const ALL: [Pylon; 8] = [
        Pylon::Barrel,
        Pylon::Danube,
        Pylon::Delta,
        Pylon::Triangle,
        Pylon::HFrame,
        Pylon::Tube,
        Pylon::Pole,
        Pylon::Guyed,
    ];
}

/// How strong a line is, by its voltage.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Voltage {
    /// Below 100 kV, or not known.
    Low,
    Kv100,
    Kv200,
    Kv300,
    Kv600,
}

impl Voltage {
    pub const ALL: [Voltage; 5] = [
        Voltage::Low,
        Voltage::Kv100,
        Voltage::Kv200,
        Voltage::Kv300,
        Voltage::Kv600,
    ];

    /// The first year a line of such a voltage stood anywhere: 110 kV in 1908, 220 kV in 1923,
    /// 380 kV in 1952 and 735 kV in 1965. The lesser ones here are those of today's farms.
    fn first_year(self) -> YearCe {
        match self {
            Voltage::Low => YearCe::PRESENT,
            Voltage::Kv100 => YearCe(1908.),
            Voltage::Kv200 => YearCe(1923.),
            Voltage::Kv300 => YearCe(1952.),
            Voltage::Kv600 => YearCe(1965.),
        }
    }
}

/// How early a country's lines were built.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Cohort {
    /// Most of today's stood by the 1970s (North America, most of Europe, Japan).
    Early,
    /// Most stood by the 1990s (South Korea, Mexico, South Africa).
    Middle,
    /// The rest.
    Late,
}

/// The share of a country's undated lines that stand in a `year`: a guess, from when its electricity
/// was built up. This is the one place the rule lives.
pub fn undated_share(cohort: Cohort, year: YearCe) -> f64 {
    const YEARS: [f64; 6] = [1908., 1929., 1950., 1974., 1991., 2015.];
    let shares = match cohort {
        Cohort::Early => [0., 0.15, 0.3, 0.75, 0.88, 1.],
        Cohort::Middle => [0., 0.03, 0.1, 0.4, 0.7, 1.],
        Cohort::Late => [0., 0., 0.02, 0.12, 0.35, 1.],
    };
    let after = YEARS.partition_point(|&y| YearCe(y) <= year);
    if after == 0 {
        return 0.;
    }
    let Some(&next) = YEARS.get(after) else {
        return 1.;
    };
    let t = (year.0 - YEARS[after - 1]) / (next - YEARS[after - 1]);
    shares[after - 1] + (shares[after] - shares[after - 1]) * t
}

/// A pylon's place on its line.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Node {
    pub lat: f64,
    pub lon: f64,
    /// It belongs to the run before or after this one, and is here for the wires' sake.
    pub lead: bool,
    /// Another line has the same pylon, which stands with that one.
    pub shared: bool,
    /// Wires go on from it to the next.
    pub wired: bool,
    /// The line ends here, in a substation.
    pub yard: bool,
    pub seed: u32,
}

/// Up to 32 pylons of a line, one after the other.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub pylon: Pylon,
    pub voltage: Voltage,
    /// Only one side of a pylon made for two circuits carries wires.
    pub one_side: bool,
    /// The first year it is known by.
    pub from: Option<u16>,
    pub cohort: Cohort,
    /// The line's own number: 0 to 1. Those with the least were built first.
    pub turn: f64,
    pub nodes: Vec<Node>,
}

impl Run {
    pub fn stands(&self, year: YearCe) -> bool {
        match self.from {
            Some(from) => YearCe(f64::from(from)) <= year,
            None => {
                year >= self.voltage.first_year() && self.turn < undated_share(self.cohort, year)
            }
        }
    }

    /// Where its nodes lie in the region of `basis` (local metres, east and south); none past its
    /// edge.
    pub fn place(&self, basis: &FrameBasis) -> Vec<Option<DVec2>> {
        let place = |n: &Node| {
            let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(n.lat, n.lon)))?;
            Some(DVec2::new(x, z))
        };
        self.nodes.iter().map(place).collect()
    }
}

/// The next number of `rest`, seven bits to a byte with the sign in the lowest one.
fn signed(rest: &mut &[u8]) -> Option<i32> {
    let mut value = 0u32;
    for shift in (0..32).step_by(7) {
        let (&byte, body) = rest.split_first()?;
        *rest = body;
        value |= u32::from(byte & 127) << shift;
        if byte < 128 {
            return Some((value >> 1) as i32 ^ -((value & 1) as i32));
        }
    }
    None
}

/// Reads an inflated power pack frame (the bake's docs give its layout).
pub fn decode_frame(raw: &[u8]) -> Result<Vec<Run>, Fault> {
    let body = raw
        .strip_prefix(FRAME_MAGIC)
        .ok_or(Fault::Header("power lines"))?;
    let cut = || Fault::Truncated { at: raw.len() };
    let (head, body) = body.split_first_chunk::<8>().ok_or_else(cut)?;
    let [runs, nodes] = [0, 4]
        .map(|k| u32::from_le_bytes([head[k], head[k + 1], head[k + 2], head[k + 3]]) as usize);
    let (rows, body) = body
        .split_at_checked(runs.saturating_mul(RUN_BYTES))
        .ok_or_else(cut)?;
    let (mut flags, mut steps) = body.split_at_checked(nodes).ok_or_else(cut)?;
    let read = rows
        .as_chunks::<RUN_BYTES>()
        .0
        .iter()
        .map(|row| {
            let (own, rest) = flags
                .split_at_checked(row[15].into())
                .ok_or(Fault::rule("more nodes in the rows than in the frame"))?;
            flags = rest;
            read_run(row, own, &mut steps)
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    if !flags.is_empty() || !steps.is_empty() {
        return Err(Fault::rule("fewer nodes in the rows than in the frame"));
    }
    Ok(read)
}

fn read_run(r: &[u8; RUN_BYTES], flags: &[u8], steps: &mut &[u8]) -> Result<Run, Fault> {
    let long = |k: usize| i32::from_le_bytes([r[k], r[k + 1], r[k + 2], r[k + 3]]);
    let short = |k: usize| u16::from_le_bytes([r[k], r[k + 1]]);
    let pylon = *Pylon::ALL
        .get(usize::from(r[8]))
        .ok_or_else(|| Fault::rule(format!("pylon {}", r[8])))?;
    let voltage = *Voltage::ALL
        .get(usize::from(r[9] & !ONE_SIDE))
        .ok_or_else(|| Fault::rule(format!("voltage class {}", r[9])))?;
    let (mut at, mut step) = ([long(0), long(4)], [0; 2]);
    let mut nodes = Vec::with_capacity(flags.len());
    for (k, flag) in flags.iter().enumerate() {
        if k > 0 {
            for axis in 0..2 {
                let bend = signed(steps).ok_or(Fault::rule("a line cut short"))?;
                step[axis] = i32::wrapping_add(step[axis], bend);
                at[axis] = at[axis].wrapping_add(step[axis]);
            }
        }
        let [lat, lon] = at;
        if lat.unsigned_abs() > 9_000_000 || lon.unsigned_abs() > 18_100_000 {
            return Err(Fault::rule(format!("place {lat}, {lon}")));
        }
        nodes.push(Node {
            lat: f64::from(lat) * 1e-5,
            lon: f64::from(lon) * 1e-5,
            lead: flag & LEAD != 0,
            shared: flag & SHARED != 0,
            wired: flag & NO_WIRE == 0,
            yard: flag & YARD != 0,
            seed: hash3([lat, lon, 0], SALT),
        });
    }
    Ok(Run {
        pylon,
        voltage,
        one_side: r[9] & ONE_SIDE != 0,
        from: Some(short(10)).filter(|&y| y != 0),
        cohort: match r[14] {
            0 => Cohort::Early,
            1 => Cohort::Middle,
            _ => Cohort::Late,
        },
        turn: f64::from(short(12)) / 65_536.,
        nodes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of runs: a kind, a voltage class, a first year, a turn, how early, and each node's
    /// flags and steps in latitude and longitude from where it was bound.
    type Row<'a> = ([u8; 2], [u16; 2], u8, &'a [(u8, [i8; 2])]);

    fn frame(rows: &[Row]) -> Vec<u8> {
        let mut out = FRAME_MAGIC.to_vec();
        let nodes: usize = rows.iter().map(|r| r.3.len()).sum();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend((nodes as u32).to_le_bytes());
        for (kinds, years, cohort, own) in rows {
            out.extend(3_770_000i32.to_le_bytes());
            out.extend((-12_160_000i32).to_le_bytes());
            out.extend(kinds);
            out.extend(years.iter().flat_map(|v| v.to_le_bytes()));
            out.extend([*cohort, own.len() as u8]);
        }
        out.extend(rows.iter().flat_map(|r| r.3.iter().map(|n| n.0)));
        for (_, _, _, own) in rows {
            for v in own.iter().skip(1).flat_map(|n| n.1) {
                out.push(((v << 1) ^ (v >> 7)) as u8);
            }
        }
        out
    }

    #[test]
    fn a_frame_reads_back_its_lines() {
        let line: &[(u8, [i8; 2])] = &[(8, [0; 2]), (2, [50, -3]), (0, [-1, 4]), (5, [0, 0])];
        let raw = frame(&[
            ([0, 131], [1956, 0], 0, line),
            ([4, 1], [0, 32_768], 2, &line[..2]),
        ]);
        let read = decode_frame(&raw).unwrap();
        assert_eq!(read.len(), 2);
        let first = &read[0];
        assert_eq!(
            (first.pylon, first.voltage),
            (Pylon::Barrel, Voltage::Kv300)
        );
        assert_eq!((first.one_side, first.from), (true, Some(1956)));
        let near = |n: &Node, lat: f64, lon: f64| {
            assert!(
                (n.lat - lat).abs() < 1e-9 && (n.lon - lon).abs() < 1e-9,
                "{n:?}"
            );
        };
        near(&first.nodes[0], 37.7, -121.6);
        near(&first.nodes[1], 37.7005, -121.60003);
        near(&first.nodes[2], 37.70099, -121.60002);
        near(&first.nodes[3], 37.70148, -121.60001);
        let flags = |n: &Node| (n.lead, n.shared, n.wired, n.yard);
        assert_eq!(
            first.nodes.iter().map(flags).collect::<Vec<_>>(),
            [
                (false, false, true, true),
                (false, true, true, false),
                (false, false, true, false),
                (true, false, false, false)
            ]
        );
        let second = &read[1];
        assert_eq!((second.pylon, second.one_side), (Pylon::HFrame, false));
        assert_eq!((second.from, second.turn), (None, 0.5));
        assert_eq!(second.nodes.len(), 2);
        // The same place has the same seed, whichever run it is read from.
        assert_eq!(first.nodes[1].seed, second.nodes[1].seed);
    }

    #[test]
    fn a_damaged_frame_is_refused() {
        let line: &[(u8, [i8; 2])] = &[(0, [0; 2]), (4, [50, -3])];
        let whole = frame(&[([0, 1], [0, 0], 0, line)]);
        assert!(decode_frame(&whole).is_ok());
        for n in 0..whole.len() {
            assert!(decode_frame(&whole[..n]).is_err(), "cut to {n}");
        }
        assert!(decode_frame(&[&whole[..], &[0]].concat()).is_err());
        assert!(decode_frame(&frame(&[([8, 1], [0, 0], 0, line)])).is_err());
        assert!(decode_frame(&frame(&[([0, 5], [0, 0], 0, line)])).is_err());
    }

    #[test]
    fn lines_come_with_the_years() {
        let run = |from, turn, cohort, voltage| Run {
            pylon: Pylon::Barrel,
            voltage,
            one_side: false,
            from,
            cohort,
            turn,
            nodes: Vec::new(),
        };
        let years =
            |r: &Run| [1900., 1929., 1950., 1974., 1991., 2026.].map(|y| r.stands(YearCe(y)));
        let dated = run(Some(1956), 0.99, Cohort::Late, Voltage::Kv300);
        assert_eq!(years(&dated), [false, false, false, true, true, true]);
        let old = run(None, 0.1, Cohort::Early, Voltage::Kv100);
        assert_eq!(years(&old), [false, true, true, true, true, true]);
        // Such a voltage had not been tried yet.
        let strong = run(None, 0.1, Cohort::Early, Voltage::Kv600);
        assert_eq!(years(&strong), [false, false, false, true, true, true]);
        let late = run(None, 0.3, Cohort::Late, Voltage::Kv200);
        assert_eq!(years(&late), [false, false, false, false, true, true]);
        let farm = run(None, 0., Cohort::Early, Voltage::Low);
        assert_eq!(years(&farm), [false, false, false, false, false, true]);
        for cohort in [Cohort::Early, Cohort::Middle, Cohort::Late] {
            let shares: Vec<f64> = (1880..2030)
                .map(|y| undated_share(cohort, YearCe(f64::from(y))))
                .collect();
            assert!(shares.is_sorted() && shares[0] == 0. && shares[149] == 1.);
        }
    }
}
