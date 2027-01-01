//! Distributary offtakes on the surveyed modern-terrain lattice. The shared
//! head pays its reach losses once. Each arm receives a share of that balance
//! and then participates in ordinary downstream accumulation.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::params::is_present_day;
use super::today_rivers::era_offtakes;
use super::{CubeLattice, HydroGraph, NO_BASIN, Routed, receiver_of};
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::table_read::{flag, only_fields};

#[derive(Clone, Debug)]
pub(crate) struct Arm {
    pub to: u32,
    pub share: f32,
    pub flow: f32,
    pub area: f32,
}

#[derive(Clone, Default)]
pub(crate) struct Deltas {
    pub forks: BTreeMap<u32, Vec<Arm>>,
    connectors: Vec<(u32, u32)>,
    reordering: Option<DeltaOrder>,
}

#[derive(Default, Clone)]
struct DeltaOrder {
    needed: BTreeSet<u32>,
    pulled: BTreeSet<u32>,
    stack: Vec<(u32, bool)>,
    ordered: Vec<u32>,
    next: usize,
}

struct Survey {
    head: u32,
    present_only: bool,
    past_only: bool,
    arms: Vec<(f32, Vec<u32>)>,
    /// Where the head's own channel goes on to, when the terrain would send it elsewhere.
    main: Option<u32>,
    /// A node that must drain into the head where the fork applies (`Offtake::above`).
    above: Option<u32>,
}

impl Survey {
    /// Whether the survey applies at the present day (`present`) or in a past era: a regulated
    /// offtake only at the present, a natural one only in the past.
    fn applies(&self, present: bool) -> bool {
        if present {
            !self.past_only
        } else {
            !self.present_only
        }
    }
}

/// The surveyed fork heads that apply at the present day (`present`) or in a past era.
#[cfg(test)]
pub(crate) fn surveyed_heads(present: bool) -> Vec<u32> {
    surveys()
        .iter()
        .filter(|s| s.applies(present))
        .map(|s| s.head)
        .collect()
}

/// A fork's fields in the delta arm table.
const FORK_FIELDS: [&str; 9] = [
    "name",
    "head",
    "main",
    "arms",
    "past_only",
    "present_only",
    "basis",
    "source",
    "geometry_source",
];

fn surveys() -> &'static [Survey] {
    static DATA: OnceLock<Vec<Survey>> = OnceLock::new();
    DATA.get_or_init(|| {
        let value: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/hydrology/delta_arms.json"))
                .expect("delta arm table");
        let lattice = CubeLattice {
            n: super::params::HYDRO_RECENT_N,
        };
        assert_eq!(value["grid_n"].as_u64(), Some(u64::from(lattice.n)));
        let node = |p: &serde_json::Value| {
            lattice.nearest(geo_to_render(latlon_to_geo(
                p[0].as_f64().unwrap(),
                p[1].as_f64().unwrap(),
            )))
        };
        value["forks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                only_fields(f, &FORK_FIELDS).expect("a delta fork's fields");
                let head = node(&f["head"]);
                let arms: Vec<_> = f["arms"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|a| {
                        let share = a["share"].as_f64().unwrap() as f32;
                        let course: Vec<_> =
                            a["course"].as_array().unwrap().iter().map(node).collect();
                        assert!(share > 0. && !course.is_empty());
                        for (from, to) in std::iter::once(head)
                            .chain(course.iter().copied())
                            .zip(&course)
                        {
                            assert!(
                                lattice.neighbours(from).contains(&Some(*to)),
                                "unconnected delta arm"
                            );
                        }
                        (share, course)
                    })
                    .collect();
                assert!(arms.iter().map(|a| a.0).sum::<f32>() < 1.);
                Survey {
                    head,
                    arms,
                    main: f.get("main").map(|p| {
                        let to = node(p);
                        assert!(lattice.neighbours(head).contains(&Some(to)));
                        to
                    }),
                    past_only: flag(f, "past_only").expect("a delta fork's flag"),
                    present_only: flag(f, "present_only").expect("a delta fork's flag"),
                    above: None,
                }
            })
            .collect()
    })
}

/// The offtakes of the past distributaries running at `age` ([`era_offtakes`]), as surveys: the
/// distributary's share of the head's water to its own next node, the rest to the left course's.
/// The fork skips whichever of the two the head already drains to.
fn era_surveys(lattice: &CubeLattice, age: YearsBp) -> Vec<Survey> {
    era_offtakes(lattice, age)
        .into_iter()
        .map(|o| Survey {
            head: o.head,
            present_only: false,
            past_only: true,
            arms: vec![(o.share, vec![o.arm]), (1.0 - o.share, vec![o.parent])],
            main: None,
            above: o.above,
        })
        .collect()
}

/// Whether a fork head is land the pass has reached, off the sea, and (in a past era) outside a
/// closed basin.
fn open_head(
    routed: &Routed,
    h: u32,
    present: bool,
    available: &impl Fn(u32) -> bool,
    burnt: &impl Fn(u32) -> bool,
) -> bool {
    available(h)
        && burnt(h)
        && !routed.ocean[h as usize]
        && (present || routed.basin_of[h as usize] == NO_BASIN)
}

impl Deltas {
    /// The forks at `age`: the surveyed ones that apply ([`Survey::applies`]), then the offtakes
    /// of the era's past distributaries ([`era_surveys`]).
    pub fn surveyed(
        lattice: &CubeLattice,
        age: YearsBp,
        routed: &Routed,
        available: impl Fn(u32) -> bool,
        burnt: impl Fn(u32) -> bool,
    ) -> Self {
        let mut result = Self::default();
        if lattice.n != super::params::HYDRO_RECENT_N {
            return result;
        }
        let present = is_present_day(age);
        let era = era_surveys(lattice, age);
        for survey in surveys().iter().chain(&era) {
            result.add_survey(lattice, routed, survey, present, &available, &burnt);
        }
        result
    }

    /// One survey's fork, where its head is open land ([`open_head`]) that drains somewhere:
    /// the head's own channel led where the survey has it ([`Self::lead_main`]), each arm that
    /// leaves that channel and doesn't run back to it, then the river
    /// above an era's offtake ([`Self::hold_above`]).
    fn add_survey(
        &mut self,
        g: &impl HydroGraph,
        routed: &Routed,
        survey: &Survey,
        present: bool,
        available: &impl Fn(u32) -> bool,
        burnt: &impl Fn(u32) -> bool,
    ) {
        let h = survey.head;
        if !survey.applies(present) || !open_head(routed, h, present, available, burnt) {
            return;
        }
        let Some(primary) = receiver_of(g, routed, h) else {
            return;
        };
        let primary = self
            .lead_main(g, routed, survey, available)
            .unwrap_or(primary);
        for (share, course) in &survey.arms {
            if self.takes_arm(g, routed, h, primary, course, available) {
                self.connectors
                    .extend(course.windows(2).map(|p| (p[0], p[1])));
                self.forks.entry(h).or_default().push(Arm {
                    to: course[0],
                    share: *share,
                    flow: 0.,
                    area: 0.,
                });
            }
        }
        self.hold_above(g, routed, survey, primary);
    }

    /// Leads the head's own channel to the survey's `main` node, unless that is off the open land
    /// or its water would come back to the head. Returns the node when it does.
    fn lead_main(
        &mut self,
        g: &impl HydroGraph,
        routed: &Routed,
        survey: &Survey,
        available: &impl Fn(u32) -> bool,
    ) -> Option<u32> {
        let (h, to) = (survey.head, survey.main?);
        let open = !routed.ocean[to as usize] && available(to);
        if !open || self.reaches(g, routed, vec![to], |v| v == h, |_| false) {
            return None;
        }
        self.connectors.push((h, to));
        Some(to)
    }

    /// Whether an arm along `course` leaves head `h` by a channel of its own over open land, and
    /// its water never comes back to the head or its own course. A previous split can also be
    /// reached on ancient terrain, so every accepted outgoing edge is followed.
    fn takes_arm(
        &self,
        g: &impl HydroGraph,
        routed: &Routed,
        h: u32,
        primary: u32,
        course: &[u32],
        available: &impl Fn(u32) -> bool,
    ) -> bool {
        let (last, upper) = course.split_last().expect("surveyed arms have a course");
        course[0] != primary
            && !course
                .iter()
                .any(|v| routed.ocean[*v as usize] || !available(*v))
            && !self.reaches(
                g,
                routed,
                vec![*last],
                |v| v == h || upper.contains(&v),
                |_| false,
            )
    }

    /// An era's offtake also holds the river above it to its head, unless the head already
    /// drains back to that node.
    fn hold_above(&mut self, g: &impl HydroGraph, routed: &Routed, survey: &Survey, primary: u32) {
        let h = survey.head;
        let Some(u) = survey
            .above
            .filter(|u| self.forks.contains_key(&h) && self.connectors.iter().all(|c| c.0 != *u))
        else {
            return;
        };
        let mut from: Vec<u32> = self.forks[&h].iter().map(|a| a.to).collect();
        from.push(primary);
        if !self.reaches(g, routed, from, |v| v == u, |v| routed.ocean[v as usize]) {
            self.connectors.push((u, h));
        }
    }

    /// Whether the water from `from` reaches a node that `stop` picks, through the connectors,
    /// receivers and forks so far; nodes `skip` picks end their branch.
    fn reaches(
        &self,
        g: &impl HydroGraph,
        routed: &Routed,
        mut pending: Vec<u32>,
        stop: impl Fn(u32) -> bool,
        skip: impl Fn(u32) -> bool,
    ) -> bool {
        let mut visited = BTreeSet::new();
        while let Some(v) = pending.pop() {
            if stop(v) {
                return true;
            }
            if skip(v) || !visited.insert(v) {
                continue;
            }
            self.downstream(g, routed, v, &mut pending);
        }
        false
    }

    /// Push where `v`'s water goes: its connector or else its receiver, and its fork's arms.
    fn downstream(&self, g: &impl HydroGraph, routed: &Routed, v: u32, pending: &mut Vec<u32>) {
        let connector = self
            .connectors
            .iter()
            .find(|(from, _)| *from == v)
            .map(|p| p.1);
        pending.extend(connector.or_else(|| receiver_of(g, routed, v)));
        if let Some(arms) = self.forks.get(&v) {
            pending.extend(arms.iter().map(|arm| arm.to));
        }
    }

    pub fn connect(&self, g: &impl HydroGraph, routed: &mut Routed) {
        for &(v, to) in &self.connectors {
            routed.receiver[v as usize] = g
                .neighbours(v)
                .iter()
                .position(|&n| n == Some(to))
                .expect("delta connector") as u8;
        }
    }

    /// Restore downstream-first order after adding an arm. Pull its existing
    /// downstream chain forward to its head, leaving other nodes in their
    /// original relative order. An emerged arm may meet an earlier-era lake.
    pub fn start_order(&mut self, g: &impl HydroGraph, routed: &Routed) {
        if self.forks.is_empty() {
            return;
        }
        let mut needed = BTreeSet::new();
        // Each arm's chain, and each connector's (one holding the river above an era's offtake
        // to its head may point a node at one the original order places later).
        let mut stack: Vec<_> = self.forks.values().flatten().map(|arm| arm.to).collect();
        stack.extend(self.connectors.iter().map(|c| c.0));
        while let Some(v) = stack.pop() {
            if routed.ocean[v as usize] || !needed.insert(v) {
                continue;
            }
            stack.extend(receiver_of(g, routed, v));
            if let Some(arms) = self.forks.get(&v) {
                stack.extend(arms.iter().map(|arm| arm.to));
            }
        }
        self.reordering = Some(DeltaOrder {
            needed,
            ordered: Vec::with_capacity(routed.order.len()),
            ..Default::default()
        });
    }

    pub fn order_bytes(&self) -> usize {
        self.reordering
            .as_ref()
            .map_or(0, |o| 4 * o.ordered.capacity())
    }

    /// Emit downstream nodes before their head. A stack entry and an input
    /// node each cost one unit, including where two offtakes are nested.
    pub fn order_step(
        &mut self,
        g: &impl HydroGraph,
        routed: &mut Routed,
        budget: u32,
    ) -> (bool, u32) {
        let Some(order) = self.reordering.as_mut() else {
            return (true, 0);
        };
        for used in 0..budget {
            if let Some((v, expanded)) = order.stack.pop() {
                if expanded {
                    order.ordered.push(v);
                    continue;
                }
                if !order.needed.remove(&v) {
                    continue;
                }
                order.pulled.insert(v);
                order.stack.push((v, true));
                if let Some(to) = receiver_of(g, routed, v) {
                    order.stack.push((to, false));
                }
                if let Some(arms) = self.forks.get(&v) {
                    order.stack.extend(arms.iter().map(|a| (a.to, false)));
                }
            } else if let Some(&v) = routed.order.get(order.next) {
                order.next += 1;
                if order.pulled.contains(&v) {
                    continue;
                }
                if order.needed.contains(&v) {
                    // A connector may have given this node a receiver that the original
                    // order places later, so pull its downstream chain forward as well.
                    order.stack.push((v, false));
                    continue;
                }
                order.stack.push((v, true));
                if let Some(arms) = self.forks.get(&v) {
                    order.stack.extend(arms.iter().map(|a| (a.to, false)));
                }
            } else {
                debug_assert_eq!(order.ordered.len(), routed.order.len());
                routed.order = std::mem::take(&mut order.ordered);
                self.reordering = None;
                return (true, used);
            }
        }
        (false, budget)
    }

    pub fn visible(&self, v: u32, q: f32) -> bool {
        let threshold = super::params::RIVER_MIN_DISCHARGE_M3S as f32;
        if q < threshold {
            return false;
        }
        self.forks.get(&v).is_none_or(|arms| {
            arms.iter().any(|a| a.flow >= threshold)
                || q - arms.iter().map(|a| a.flow).sum::<f32>() >= threshold
        })
    }

    /// Divide a head's available water and effective contributing area.
    /// Return what continues into the primary channel.
    pub fn distribute(
        &mut self,
        head: u32,
        flow: f32,
        area: f32,
        mut deliver: impl FnMut(u32, f32, f32),
    ) -> (f32, f32) {
        let mut remaining = (flow, area);
        if let Some(arms) = self.forks.get_mut(&head) {
            for arm in arms {
                arm.flow = flow * arm.share;
                arm.area = area * arm.share;
                deliver(arm.to, arm.flow, arm.area);
                remaining.0 -= arm.flow;
                remaining.1 -= arm.area;
            }
        }
        remaining
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hydrology::graph::{Down, GraphBuild};

    #[test]
    fn a_receding_fork_preserves_only_arms_with_drawable_discharge() {
        let mut deltas = Deltas::default();
        deltas.forks.insert(
            1,
            vec![Arm {
                to: 3,
                share: 0.75,
                flow: 0.,
                area: 0.,
            }],
        );
        deltas.distribute(1, 24., 40., |_, _, _| {});
        assert!(!deltas.visible(1, 24.));
        deltas.distribute(1, 40., 40., |_, _, _| {});
        assert!(deltas.visible(1, 40.));
        let mut build = GraphBuild::new(vec![1, 3]).with_deltas(&deltas, |_| 40., Down::River);
        while !build
            .step(
                &CubeLattice { n: 4 },
                &|_| Down::Ocean(4),
                &|_| (40., 40., 2.),
                &[],
                1,
            )
            .0
        {}
        let graph = build.finish();
        assert_eq!(graph.nodes().len(), 2);
        assert_eq!(graph.nodes()[0].down, Down::River(1));
        assert_eq!(graph.nodes()[0].discharge_m3s, 30.);
    }

    #[test]
    fn ancient_delta_order_waits_for_both_heads_when_an_arm_also_forks() {
        use crate::hydrology::{GridGraph, RECEIVER_NONE};
        let grid = GridGraph {
            rows: 2,
            cols: 3,
            spacing_m: 1000.,
        };
        let targets = [Some(1), Some(2), None, Some(4), Some(5), None];
        let mut r = Routed {
            elevation_m: vec![0.; 6],
            ocean: vec![false, false, true, false, false, true],
            filled_m: vec![0.; 6],
            receiver: targets
                .iter()
                .enumerate()
                .map(|(v, t)| {
                    t.map_or(RECEIVER_NONE, |to| {
                        grid.neighbours(v as u32)
                            .iter()
                            .position(|n| *n == Some(to))
                            .unwrap() as u8
                    })
                })
                .collect(),
            order: vec![1, 0, 4, 3],
            basins: vec![],
            basin_of: vec![NO_BASIN; 6],
            held: vec![],
            submerged: vec![],
            blocked: vec![],
        };
        let mut d = Deltas::default();
        d.forks.insert(
            0,
            vec![Arm {
                to: 3,
                share: 0.25,
                flow: 0.,
                area: 0.,
            }],
        );
        d.forks.insert(
            3,
            vec![Arm {
                to: 1,
                share: 0.25,
                flow: 0.,
                area: 0.,
            }],
        );
        d.start_order(&grid, &r);
        while !d.order_step(&grid, &mut r, 1).0 {}
        assert_eq!(r.order, [1, 4, 3, 0]);
    }

    /// A 3 × 3 grid whose rows run east into a sea in the last column.
    fn rows_to_the_sea() -> (crate::hydrology::GridGraph, Routed) {
        use crate::hydrology::{GridGraph, RECEIVER_NONE};
        let grid = GridGraph {
            rows: 3,
            cols: 3,
            spacing_m: 1000.,
        };
        let ocean: Vec<bool> = (0..9).map(|v| v % 3 == 2).collect();
        let receiver = (0..9u32)
            .map(|v| {
                if ocean[v as usize] {
                    return RECEIVER_NONE;
                }
                let k = grid.neighbours(v).iter().position(|n| *n == Some(v + 1));
                k.unwrap() as u8
            })
            .collect();
        let routed = Routed {
            elevation_m: vec![0.; 9],
            ocean,
            filled_m: vec![0.; 9],
            receiver,
            order: vec![1, 0, 4, 3, 7, 6],
            basins: vec![],
            basin_of: vec![NO_BASIN; 9],
            held: vec![],
            submerged: vec![],
            blocked: vec![],
        };
        (grid, routed)
    }

    fn survey(head: u32, course: Vec<u32>, above: Option<u32>) -> Survey {
        Survey {
            head,
            present_only: false,
            past_only: false,
            arms: vec![(0.25, course)],
            main: None,
            above,
        }
    }

    #[test]
    fn a_survey_takes_only_arms_that_leave_their_head_for_good() {
        let (grid, routed) = rows_to_the_sea();
        let yes = |_| true;
        let mut d = Deltas::default();
        // 0 splits south to 3, whose row reaches the sea without coming back.
        d.add_survey(&grid, &routed, &survey(0, vec![3], None), true, &yes, &yes);
        assert_eq!(d.forks[&0].iter().map(|a| a.to).collect::<Vec<_>>(), [3]);
        // 3's arm north to 0 would run back to 3 through 0's own fork.
        d.add_survey(&grid, &routed, &survey(3, vec![0], None), true, &yes, &yes);
        // 4's arm onto its own receiver, 7's into the sea and 6's over unreached land are dropped.
        d.add_survey(&grid, &routed, &survey(4, vec![5], None), true, &yes, &yes);
        d.add_survey(&grid, &routed, &survey(7, vec![5], None), true, &yes, &yes);
        d.add_survey(
            &grid,
            &routed,
            &survey(6, vec![3], None),
            true,
            &|v| v != 3,
            &yes,
        );
        assert_eq!(d.forks.keys().copied().collect::<Vec<_>>(), [0]);
        // A head off the reached land, in the sea or in a past closed basin forks nowhere.
        let mut basin = routed.clone();
        basin.basin_of[6] = 0;
        let no_six = |v| v != 6;
        d.add_survey(
            &grid,
            &routed,
            &survey(6, vec![3], None),
            true,
            &no_six,
            &yes,
        );
        d.add_survey(
            &grid,
            &routed,
            &survey(6, vec![3], None),
            true,
            &yes,
            &no_six,
        );
        d.add_survey(&grid, &basin, &survey(6, vec![3], None), false, &yes, &yes);
        d.add_survey(&grid, &routed, &survey(2, vec![5], None), true, &yes, &yes);
        assert_eq!(d.forks.len(), 1);
        // In a past closed basin the present-day fork still applies.
        d.add_survey(&grid, &basin, &survey(6, vec![3], None), true, &yes, &yes);
        assert!(d.forks.contains_key(&6));
    }

    #[test]
    fn a_survey_leads_the_heads_own_channel() {
        let (grid, routed) = rows_to_the_sea();
        let yes = |_| true;
        let led = |main: u32, available: &dyn Fn(u32) -> bool| {
            let mut d = Deltas::default();
            let mut s = survey(3, vec![6], None);
            s.main = Some(main);
            d.add_survey(&grid, &routed, &s, true, &available, &yes);
            d
        };
        // 3 drains east to 4; its own channel is led to 0, whose row runs to the sea, and the
        // arm to 6 still leaves it.
        let d = led(0, &yes);
        assert_eq!(d.connectors, [(3, 0)]);
        assert_eq!(d.forks[&3].iter().map(|a| a.to).collect::<Vec<_>>(), [6]);
        // Over unreached land the channel keeps its own way.
        let d = led(0, &|v| v != 0);
        assert!(d.connectors.is_empty() && d.forks.contains_key(&3));
    }

    #[test]
    fn an_era_offtake_holds_the_river_above_it_unless_its_water_comes_back() {
        let (grid, routed) = rows_to_the_sea();
        let yes = |_| true;
        let mut d = Deltas::default();
        // 0 drains east, away from 3: it is held to 3.
        d.add_survey(
            &grid,
            &routed,
            &survey(3, vec![6], Some(0)),
            true,
            &yes,
            &yes,
        );
        assert_eq!(d.connectors, [(0, 3)]);
        // 7 is downstream of 6's arm: holding it to 6 would make a loop.
        let mut d = Deltas::default();
        d.add_survey(
            &grid,
            &routed,
            &survey(3, vec![6], Some(7)),
            true,
            &yes,
            &yes,
        );
        assert!(d.connectors.is_empty());
        // No arm taken, nothing held.
        d.add_survey(
            &grid,
            &routed,
            &survey(4, vec![5], Some(1)),
            true,
            &yes,
            &yes,
        );
        assert!(d.connectors.is_empty());
    }

    #[test]
    fn surveyed_forks_only_on_the_recent_lattice() {
        let (_, routed) = rows_to_the_sea();
        let d = Deltas::surveyed(
            &CubeLattice { n: 4 },
            YearsBp(0.),
            &routed,
            |_| true,
            |_| true,
        );
        assert!(d.forks.is_empty() && d.connectors.is_empty());
    }

    #[test]
    fn surveyed_farakka_is_the_only_regulated_offtake() {
        let heads: Vec<_> = surveys()
            .iter()
            .filter(|s| s.present_only)
            .map(|s| s.head)
            .collect();
        assert_eq!(heads, [217333]);
        assert_eq!(surveys().iter().find(|s| s.past_only).unwrap().head, 220035);
        assert_eq!(surveys().len(), 8);
    }

    #[test]
    fn split_conserves_flow_and_area_and_draws_both_arms_from_the_same_bed() {
        let mut deltas = Deltas::default();
        deltas.forks.insert(
            1,
            vec![Arm {
                to: 3,
                share: 0.25,
                flow: 0.,
                area: 0.,
            }],
        );
        let mut delivered = Vec::new();
        let main = deltas.distribute(1, 200., 40., |t, q, a| delivered.push((t, q, a)));
        assert_eq!(main, (150., 30.));
        assert_eq!(delivered, [(3, 50., 10.)]);
        let mut build =
            GraphBuild::new(vec![0, 1, 2, 3]).with_deltas(&deltas, |_| 200., Down::River);
        let lattice = CubeLattice { n: 4 };
        while !build
            .step(
                &lattice,
                &|v| match v {
                    0 => Down::River(1),
                    1 => Down::River(2),
                    _ => Down::Ocean(4),
                },
                &|v| (200., 40., if v == 0 { 4. } else { 10. }),
                &[],
                1,
            )
            .0
        {}
        let graph = build.finish();
        let nodes = graph.nodes();
        assert_eq!(graph.index_of(1), Some(1));
        assert_eq!(
            (nodes[1].discharge_m3s, nodes[2].discharge_m3s),
            (150., 50.)
        );
        assert_eq!(nodes[1].bed_m, nodes[2].bed_m);
        assert_eq!(nodes[2].bed_m, 4.);
        assert_eq!(nodes[1].down, Down::River(3));
        assert_eq!(nodes[2].down, Down::River(4));
        // The arm repeats its head's lattice node, and the era still crosses the worker's wire
        // (2026-12-21: the strict order check refused every era with a fork on the web).
        assert_eq!(nodes[1].node, nodes[2].node);
        let era = crate::hydrology::EraHydrology::with_rivers(lattice, vec![], graph);
        let back = crate::hydrology::EraHydrology::from_bytes(&era.to_bytes());
        assert_eq!(back.expect("the era decodes"), era);
    }
    #[test]
    fn an_arm_reached_before_its_head_still_follows_its_new_receiver() {
        use crate::hydrology::{GridGraph, RECEIVER_NONE};
        // 0 1 2      0 -> 1 -> 2 (ocean); 3 -> 1 originally; 4 -> 5 (ocean).
        // 3 4 5      Arm 0 => [3, 4]: connector 3 -> 4.
        let grid = GridGraph {
            rows: 2,
            cols: 3,
            spacing_m: 1000.,
        };
        let targets = [Some(1), Some(2), None, Some(1), Some(5), None];
        let mut r = Routed {
            elevation_m: vec![0.; 6],
            ocean: vec![false, false, true, false, false, true],
            filled_m: vec![0.; 6],
            receiver: targets
                .iter()
                .enumerate()
                .map(|(v, t)| {
                    t.map_or(RECEIVER_NONE, |to| {
                        grid.neighbours(v as u32)
                            .iter()
                            .position(|n| *n == Some(to))
                            .unwrap() as u8
                    })
                })
                .collect(),
            order: vec![1, 3, 0, 4],
            basins: vec![],
            basin_of: vec![NO_BASIN; 6],
            held: vec![],
            submerged: vec![],
            blocked: vec![],
        };
        let mut d = Deltas::default();
        d.forks.insert(
            0,
            vec![Arm {
                to: 3,
                share: 0.25,
                flow: 0.,
                area: 0.,
            }],
        );
        d.connectors.push((3, 4));
        d.connect(&grid, &mut r);
        d.start_order(&grid, &r);
        while !d.order_step(&grid, &mut r, 1).0 {}
        let pos = |v: u32| r.order.iter().position(|&x| x == v).unwrap();
        for &v in &r.order {
            if let Some(to) = receiver_of(&grid, &r, v)
                && !r.ocean[to as usize]
            {
                assert!(
                    pos(to) < pos(v),
                    "{v} precedes its receiver {to} in {:?}",
                    r.order
                );
            }
        }
    }
}
