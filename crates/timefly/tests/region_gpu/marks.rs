//! GPU test for `terrain.wesl`'s `ground_marks`: a canal dug under a bridge isn't painted too.
use super::white_water::{evaluate, wesl_const, wesl_fn, wesl_struct};
use timefly::terrain::marks::{MARK_SLOTS, mark_slots};
use timefly_core::landmarks::marks::Mark;

const TERRAIN: &str = include_str!("../../assets/shaders/terrain.wesl");
const TABLE: &str = include_str!("../../assets/shaders/terrain_table.wesl");

/// The marks' section first, then the queries: `morph` = (x, z, footprint, dug).
const MARKS_ENTRY: &str = r#"
struct PatchInstance { cells: vec4<u32>, morph: vec4<f32> }
struct Patches { patches: array<PatchInstance> }
@group(0) @binding(0) var<storage, read> terrain: Patches;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = MARK_SLOTS + id.x;
    if n >= arrayLength(&terrain.patches) { return; }
    let q = terrain.patches[n].morph;
    let marks = ground_marks(q.xy, q.z, q.w > 0.0);
    out[id.x] = vec4<f32>(marks.pond, marks.cover.yzw);
}
"#;

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_paints_no_canal_where_it_is_dug() {
    let mut src = format!("const MARK_SLOT: u32 = 0u;\nconst MARK_SLOTS: u32 = {MARK_SLOTS}u;\n");
    for c in [
        "MARK_BUCKET_SLOTS",
        "MARK_SUB",
        "MARK_SUB_SLOTS",
        "MARK_REF_SLOTS",
        "DUG_CANAL_HALF_M",
        "POND_HALF_M",
    ] {
        src += &format!("{}\n", wesl_const(TERRAIN, c));
    }
    src += &wesl_struct(TERRAIN, "GroundMarks");
    src += &wesl_fn(TABLE, "terrain_patch");
    src += &wesl_fn(TABLE, "patch_cell");
    src += &wesl_fn(TERRAIN, "ground_marks");
    src += MARKS_ENTRY;

    // A wide canal along x, and a narrow one that crosses it.
    let canal = |a: [f64; 2], b: [f64; 2], half: f64| Mark::Water {
        a: a.into(),
        b: b.into(),
        half: [half; 2],
    };
    let marks = [
        canal([-100.0, 0.0], [100.0, 0.0], 25.0),
        canal([0.0, -100.0], [0.0, 100.0], 4.0),
        // A pond.
        canal([300.0, 0.0], [340.0, 0.0], 70.0),
    ];
    let mut slots = mark_slots(&marks);
    assert_eq!(slots.len(), MARK_SLOTS);
    let points = [
        // (x, z, dug), and the pond, water and quay there.
        ([50.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([50.0, 25.5, 0.0], [0.0, 0.0, 1.0]),
        ([50.0, 0.0, 1.0], [0.0, 0.0, 0.0]),
        ([50.0, 25.5, 1.0], [0.0, 0.0, 0.0]),
        ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 60.0, 1.0], [0.0, 1.0, 0.0]),
        ([50.0, 60.0, 1.0], [0.0, 0.0, 0.0]),
        ([320.0, 50.0, 0.0], [1.0, 1.0, 0.0]),
        ([320.0, 100.0, 0.0], [0.0, 0.0, 0.0]),
    ];
    for ([x, z, dug], _) in points {
        slots.push(timefly::terrain::material::PatchInstance {
            morph: [x, z, 0.2, dug],
            ..Default::default()
        });
    }
    let got = evaluate(src, bytemuck::cast_slice(&slots));
    for (([x, z, dug], want), got) in points.iter().zip(&got) {
        assert!(
            (0..3).all(|i| (got[i] - want[i]).abs() < 1e-3),
            "at ({x}, {z}), dug {dug}: {got:?}, not {want:?}"
        );
    }
}
