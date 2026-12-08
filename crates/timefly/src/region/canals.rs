//! The canals' courses (landmark plan Task 11): the separate ODbL database baked from
//! OpenStreetMap (`assets/landmarks/canals.tfc`, data/README.md "Canal courses"), carried in the
//! binary as the estuary lines are, so a region's water can be graded from the first region on
//! ([`timefly_core::landmarks::canals::grade`]).

use std::sync::OnceLock;
use timefly_core::landmarks::canals::Courses;

/// The shipped canal courses.
pub fn courses() -> &'static Courses {
    static COURSES: OnceLock<Courses> = OnceLock::new();
    COURSES.get_or_init(|| {
        Courses::parse(include_bytes!("../../assets/landmarks/canals.tfc"))
            .expect("the shipped canal courses")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::canals::table;

    #[test]
    fn every_reach_in_the_table_has_a_course() {
        let c = courses();
        for reach in table().reaches() {
            let course = c.get(&reach.id).unwrap_or_else(|| panic!("{}", reach.id));
            assert!(course.points.len() >= 2, "{}", reach.id);
        }
        assert_eq!(c.courses().len(), table().reaches().count());
    }
}
