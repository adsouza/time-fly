//! M4 Task 13 (ruling R13-3): the terrain's height texture with its river-floor mips is built in
//! one allocation of its final size.
//!
//! Since the river-aware vertices (PR #21), `height_image` appended the river-floor mips to a
//! clone of the heights and then copied the lot into the image. The clone grew by reallocation
//! (to about twice the heights) and the copy doubled it again: some 15 MB of short-lived, oddly
//! sized blocks per region field. macOS's allocator keeps freed large blocks resident and reuses
//! them only for the same size, so every region entered left about 5.5 MiB more footprint: the
//! benches' memory cycles crept by that much a cycle (bisected to that merge; with the data built
//! in one allocation of exactly its size the creep is gone).
//!
//! This binary counts the bytes allocated while `height_image` runs, so it holds only this test
//! (the counter is global).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use timefly::terrain::material::height_image;
use timefly_core::worldgen::REGION_SIZE_M;
use timefly_core::worldgen::generate::Field;

struct Counting;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(by: usize) {
    let now = CURRENT.fetch_add(by, Ordering::SeqCst) + by;
    PEAK.fetch_max(now, Ordering::SeqCst);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // Counted as a fresh block alongside the old one: a moving realloc holds both at once.
        grew(new_size);
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if p.is_null() {
            CURRENT.fetch_sub(new_size, Ordering::SeqCst);
        } else {
            CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
        }
        p
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn the_height_texture_is_built_in_one_allocation() {
    // A full-resolution inner field (1,025 texels a side), dry: its river-floor mips are all
    // "no river", the same size as any region's.
    let res = 1025u32;
    let n = (res * res) as usize;
    let field = Field::dry(res, REGION_SIZE_M, vec![300.0; n], vec![[6, 0, 0, 0]; n]);

    let before = CURRENT.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let image = height_image(&field);
    let peak = PEAK.load(Ordering::SeqCst) - before;

    let data = image.data.as_ref().expect("the heights carry their data");
    let heights = n * 4;
    // The heights and every mip, `res >> j` a side for j = 1..=10.
    let mips: usize = (1..=res.ilog2())
        .map(|j| ((res >> j) as usize).pow(2) * 4)
        .sum();
    assert_eq!(data.len(), heights + mips);
    assert_eq!(image.texture_descriptor.mip_level_count, 1 + res.ilog2());
    // The mips' own vectors (about a third of the heights) and the image's data once: no
    // grown clone, no second copy.
    assert!(
        peak <= data.len() + mips + 64 * 1024,
        "{peak} bytes allocated at the peak for {} bytes of texture data (mips {mips})",
        data.len()
    );
}
