use std::collections::HashMap;

use super::plates::bounds;
use super::*;
use timefly_core::landmarks::wrecks::shipped;

fn states() -> impl Iterator<Item = (&'static Wreck, State)> {
    shipped()
        .iter()
        .flat_map(|w| w.stages.iter().map(move |s| (w, s.state)))
}

/// All of a wreck, built at once.
fn whole(wreck: &'static Wreck, state: State, years: f32) -> Made {
    let mut made = Made::default();
    std::thread::scope(|threads| {
        let jobs = jobs(wreck, state, years);
        let running: Vec<_> = jobs.into_iter().map(|job| threads.spawn(job)).collect();
        for job in running {
            let more = job.join().unwrap();
            made.parts.extend(more.parts);
            made.solid.extend(more.solid);
        }
    });
    made
}

fn corners(made: &Made) -> usize {
    made.parts.iter().map(|p| p.mesh.count_vertices()).sum()
}

fn spread(made: &Made) -> [Vec3; 2] {
    let points = made.parts.iter().flat_map(|part| {
        let points = part.mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap();
        let each = part.at.iter();
        each.flat_map(move |at| points.iter().map(|p| at.transform_point(Vec3::from(*p))))
    });
    points.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
        [lo.min(p), hi.max(p)]
    })
}

#[test]
fn every_wreck_has_a_model_of_its_size_that_lies_on_the_bed_in_the_nymphs_reach() {
    use timefly_core::flight::dive::MAX_DEPTH_M;
    let mut heavy = Vec::new();
    for (wreck, state) in states() {
        let name = &wreck.name;
        let settled = whole(wreck, state, 60.0);
        let [lo, hi] = spread(&settled);
        let long = (hi.x - lo.x) as f64;
        println!(
            "{name} {state:?}: {lo} to {hi}, {} plates, {} corners",
            settled.solid.len(),
            corners(&settled)
        );
        assert!(long > 0.6 * wreck.length_m, "{name}: {long} m long");
        assert!(long < 1.4 * wreck.length_m + 12.0, "{name}: {long} m long");
        assert!(hi.y > 0.5, "{name} is under the bed");
        let top_m = wreck
            .bed_m(wreck.length_m / 2.0)
            .max(wreck.bed_m(-wreck.length_m / 2.0));
        assert!(-top_m < MAX_DEPTH_M + 2.0, "{name} lies too deep");
        // Ocean Atlas bears the surface itself.
        let least_m = if wreck.ship.is_art() { 0.4 } else { 1.0 };
        assert!(
            f64::from(hi.y) - wreck.depth_m < -least_m,
            "{name} breaks the surface: {hi}"
        );
        let corners = corners(&settled);
        if corners >= 420_000 {
            heavy.push(format!("{name}: {corners} corners"));
        }
        for mesh in settled.parts.iter().map(|p| &p.mesh) {
            for a in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                let v = mesh.attribute(a).unwrap().as_float3().unwrap();
                assert!(v.iter().flatten().all(|x| x.is_finite()), "{name}");
            }
        }
    }
    assert!(heavy.is_empty(), "{heavy:?}");
}

/// The bodies of the jars among a ship's solid parts: what hangs together, is no bigger than one and
/// is turned finely enough to be one. Each is the box round it and its triangles.
fn jars(h: &Hulk) -> Vec<([Vec3; 2], Vec<[Vec3; 3]>)> {
    let corner = |p: Vec3| (p * 5_000.0).round().as_ivec3();
    let mut found: HashMap<IVec3, usize> = HashMap::new();
    let mut lead: Vec<usize> = Vec::new();
    fn root(lead: &[usize], mut k: usize) -> usize {
        while lead[k] != k {
            k = lead[k];
        }
        k
    }
    for (k, t) in h.solid_parts().iter().enumerate() {
        lead.push(k);
        for p in t {
            let near = *found.entry(corner(*p)).or_insert(k);
            let (a, b) = (root(&lead, near), root(&lead, k));
            lead[a.max(b)] = a.min(b);
        }
    }
    let mut bodies: HashMap<usize, Vec<[Vec3; 3]>> = HashMap::new();
    for (k, t) in h.solid_parts().iter().enumerate() {
        bodies.entry(root(&lead, k)).or_default().push(*t);
    }
    bodies
        .into_values()
        .filter(|body| body.len() > 120)
        .map(|body| {
            let round = body.iter().map(|t| bounds(*t));
            let round = round.reduce(|[a, b], [c, d]| [a.min(c), b.max(d)]);
            (round.unwrap(), body)
        })
        .filter(|([lo, hi], _)| lo.distance(*hi) < 2.5)
        .collect()
}

/// Whether the line from `a` to `b` goes through the triangle.
fn pierces([a, b]: [Vec3; 2], [p, q, r]: [Vec3; 3]) -> bool {
    let side = |x: Vec3, y: Vec3, z: Vec3, w: Vec3| (y - x).cross(z - x).dot(w - x);
    let (from, to) = (side(p, q, r, a), side(p, q, r, b));
    let round = [side(a, b, p, q), side(a, b, q, r), side(a, b, r, p)];
    from * to < 0.0 && (round.iter().all(|s| *s > 0.0) || round.iter().all(|s| *s < 0.0))
}

#[test]
fn no_jar_passes_through_another() {
    for (h, least) in [
        (timber::uluburun(State::Broken), 50),
        (timber::uluburun(State::Mound), 50),
        (timber::antikythera(State::Broken), 100),
        (timber::antikythera(State::Mound), 100),
    ] {
        let jars = jars(&h);
        println!("{} jars", jars.len());
        assert!(jars.len() > least, "only {} jars", jars.len());
        for (k, (round, jar)) in jars.iter().enumerate() {
            for (other_round, other) in &jars[..k] {
                let apart = |[lo, hi]: [Vec3; 2], [from, to]: [Vec3; 2]| {
                    lo.cmpgt(to).any() || hi.cmplt(from).any()
                };
                if apart(*round, *other_round) {
                    continue;
                }
                for (one, two) in [(jar, other), (other, jar)] {
                    let edges = one
                        .iter()
                        .flat_map(|[a, b, c]| [[*a, *b], [*b, *c], [*c, *a]]);
                    for edge in edges {
                        let through = two.iter().any(|t| pierces(edge, *t));
                        assert!(!through, "two jars cross at {}", edge[0]);
                    }
                }
            }
        }
    }
}

#[test]
fn things_grow_on_a_wreck_as_the_years_pass() {
    assert!(Sea::CORAL.after(1.0).stands < 1.0);
    assert!(Sea::CORAL.after(80.0).stands > 6.5);
    let yongala = shipped().iter().find(|w| w.ship == Ship::Yongala).unwrap();
    let corners = |years| corners(&settle(yongala, State::Whole, years));
    assert!(corners(110.0) > corners(0.0));
}
