//! Cooperative scheduling of CPU work shared by the game and synchronous tools, and what that
//! work says it is doing ([`Doing`]) to a player waiting for it.

/// A scheduling point between bounded units of work. The caller owns the frame budget.
pub trait Checkpoint: Send {
    fn checkpoint(&mut self) -> impl Future<Output = ()> + Send;

    /// The work tells whoever waits for it what it does from here on.
    fn doing(&mut self, _doing: Doing) {}
}

/// Offline generation and synchronous queries run through the same algorithms without yielding.
impl Checkpoint for () {
    async fn checkpoint(&mut self) {}
}

/// The steps between a dive into a new era and its region, in the order they come. Each is long
/// enough on a phone to be told apart, so the player sees that the wait moves on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Step {
    /// Downloading the world's tables: a web game's first region can be asked for before they are in.
    World = 1,
    /// Loading the era's frames, climate and terrain tiles.
    Maps,
    /// The era's continental pass: sampling its lattice.
    Continents,
    /// Straits and today's river courses.
    Courses,
    /// Routing the water downhill, and the flats it crosses.
    Slopes,
    /// The distance to the coast and each node's own runoff.
    Rain,
    /// Gathering the runoff into rivers and lakes.
    Rivers,
    /// Loading the tiles under the lakes near the region.
    LakeBeds,
    /// Loading the climate and land-use grids.
    Climate,
    /// The region's prep: its coarse lattice and lakes.
    Hills,
    /// Refining its rivers, their boulders and the coast.
    Valleys,
    /// Its rows of ground.
    Ground,
    /// The ecology pass, too short for a step of its own, and the land-use pass.
    Fields,
    /// City footprints, landmarks' grades and the rest.
    Finish,
}

impl Step {
    pub const ALL: [Step; 14] = [
        Step::World,
        Step::Maps,
        Step::Continents,
        Step::Courses,
        Step::Slopes,
        Step::Rain,
        Step::Rivers,
        Step::LakeBeds,
        Step::Climate,
        Step::Hills,
        Step::Valleys,
        Step::Ground,
        Step::Fields,
        Step::Finish,
    ];
}

/// The step long work is at and, where it can be counted, how much of it is done (0 to 99 %).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Doing {
    pub step: Step,
    pub percent: Option<u8>,
}

impl From<Step> for Doing {
    fn from(step: Step) -> Doing {
        Doing {
            step,
            percent: None,
        }
    }
}

impl Doing {
    /// `step` with `done` of `total` behind it.
    pub fn counted(step: Step, done: u64, total: u64) -> Doing {
        let percent = (done * 100).checked_div(total).unwrap_or(0).min(99) as u8;
        Doing {
            step,
            percent: Some(percent),
        }
    }

    /// As one number that grows as the work moves on: never 0.
    pub fn code(self) -> u32 {
        u32::from(self.step as u8) << 8 | self.percent.map_or(0, |p| u32::from(p) + 1)
    }

    /// The inverse of [`code`](Self::code); `None` for a number it never gives.
    pub fn from_code(code: u32) -> Option<Doing> {
        let step = Step::ALL.into_iter().find(|&s| s as u32 == code >> 8)?;
        let percent = match code & 0xff {
            0 => None,
            p @ 1..=100 => Some(p as u8 - 1),
            _ => return None,
        };
        Some(Doing { step, percent })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doing_survives_its_code_and_codes_grow_with_the_work() {
        let mut last = 0;
        for step in Step::ALL {
            let counted = (0..100).map(|p| Doing::counted(step, p, 100));
            for doing in std::iter::once(Doing::from(step)).chain(counted) {
                assert!(doing.code() > last, "{doing:?}");
                last = doing.code();
                assert_eq!(Doing::from_code(last), Some(doing));
            }
        }
        let first = Step::World as u32;
        for bad in [0, 1, first << 8 | 101, (last >> 8 | 0x80) << 8, u32::MAX] {
            assert_eq!(Doing::from_code(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_count_never_reads_100_before_its_step_is_over() {
        let percent = |done, total| Doing::counted(Step::Ground, done, total).percent;
        assert_eq!(percent(0, 0), Some(0));
        assert_eq!(percent(1, 3), Some(33));
        assert_eq!(percent(3, 3), Some(99));
    }
}
