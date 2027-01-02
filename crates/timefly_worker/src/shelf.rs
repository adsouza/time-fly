//! Regions kept on disk, for the game to come back to: its neighbours are made ahead of need, and
//! a region is 40 MB, too much to hold several of in memory. Each is kept as the very bytes of
//! its [`FromWorker::Done`](timefly_worldgen::remote::FromWorker::Done).

/// Where the regions' bytes go: a fixed number of slots of any size.
pub trait Disk {
    fn slots(&self) -> usize;
    /// Replaces what `slot` holds; whether all of it was written.
    fn write(&mut self, slot: usize, bytes: &[u8]) -> bool;
    /// Writes `bytes` into `slot` starting at byte `offset`; whether all of it was written.
    fn write_at(&mut self, slot: usize, offset: usize, bytes: &[u8]) -> bool;
    /// What `slot` holds, `len` bytes of it.
    fn read(&mut self, slot: usize, len: usize) -> Option<Vec<u8>>;
    /// Gives `slot`'s space back.
    fn clear(&mut self, slot: usize);
}

#[derive(Clone, Copy)]
struct Kept {
    id: u32,
    len: usize,
}

/// The regions kept, by id. Without a disk it keeps none.
#[derive(Default)]
pub(crate) struct Shelf {
    disk: Option<Box<dyn Disk>>,
    kept: Vec<Option<Kept>>,
}

impl Shelf {
    pub fn new(disk: Box<dyn Disk>) -> Shelf {
        Shelf {
            kept: vec![None; disk.slots()],
            disk: Some(disk),
        }
    }

    pub fn slots(&self) -> usize {
        self.kept.len()
    }

    /// Keeps region `id`; `false` without a free slot or room on the disk.
    pub fn put(&mut self, id: u32, bytes: &[u8]) -> bool {
        self.forget(id);
        let (Some(disk), Some(slot)) = (
            self.disk.as_mut(),
            self.kept.iter().position(Option::is_none),
        ) else {
            return false;
        };
        if !disk.write(slot, bytes) {
            disk.clear(slot);
            return false;
        }
        self.kept[slot] = Some(Kept {
            id,
            len: bytes.len(),
        });
        true
    }

    /// Streams region `id` into a free slot via `write`, clearing any previous bytes first so
    /// a smaller replacement never leaves a stale tail on disk.
    pub fn put_stream(
        &mut self,
        id: u32,
        write: impl FnOnce(&mut dyn FnMut(usize, &[u8]) -> bool) -> Option<usize>,
    ) -> bool {
        self.forget(id);
        let (Some(disk), Some(slot)) = (
            self.disk.as_mut(),
            self.kept.iter().position(Option::is_none),
        ) else {
            return false;
        };
        disk.clear(slot);
        let mut sink = |offset: usize, bytes: &[u8]| disk.write_at(slot, offset, bytes);
        let Some(len) = write(&mut sink) else {
            disk.clear(slot);
            return false;
        };
        self.kept[slot] = Some(Kept { id, len });
        true
    }

    /// Region `id`'s bytes; it stays kept.
    pub fn get(&mut self, id: u32) -> Option<Vec<u8>> {
        let slot = self.slot_of(id)?;
        let len = self.kept[slot]?.len;
        self.disk.as_mut()?.read(slot, len)
    }

    pub fn forget(&mut self, id: u32) {
        if let Some(slot) = self.slot_of(id) {
            self.kept[slot] = None;
            if let Some(disk) = &mut self.disk {
                disk.clear(slot);
            }
        }
    }

    fn slot_of(&self, id: u32) -> Option<usize> {
        self.kept.iter().position(|k| k.is_some_and(|k| k.id == id))
    }
}

/// A disk in memory, for tests here and in the game's crates.
#[cfg(not(target_arch = "wasm32"))]
pub struct MemoryDisk {
    pub slots: Vec<Vec<u8>>,
    /// The most bytes it holds in all.
    pub room: usize,
}

#[cfg(not(target_arch = "wasm32"))]
impl MemoryDisk {
    pub fn new(slots: usize) -> MemoryDisk {
        MemoryDisk {
            slots: vec![Vec::new(); slots],
            room: usize::MAX,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Disk for MemoryDisk {
    fn slots(&self) -> usize {
        self.slots.len()
    }

    fn write(&mut self, slot: usize, bytes: &[u8]) -> bool {
        self.slots[slot].clear();
        if self.slots.iter().map(Vec::len).sum::<usize>() + bytes.len() > self.room {
            return false;
        }
        self.slots[slot].extend_from_slice(bytes);
        true
    }

    fn write_at(&mut self, slot: usize, offset: usize, bytes: &[u8]) -> bool {
        let Some(end) = offset.checked_add(bytes.len()) else {
            return false;
        };
        let new_len = self.slots[slot].len().max(end);
        let others: usize = self
            .slots
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != slot)
            .map(|(_, b)| b.len())
            .sum();
        if others.saturating_add(new_len) > self.room {
            return false;
        }
        if new_len > self.slots[slot].len() {
            self.slots[slot].resize(new_len, 0);
        }
        self.slots[slot][offset..end].copy_from_slice(bytes);
        true
    }

    fn read(&mut self, slot: usize, len: usize) -> Option<Vec<u8>> {
        (self.slots[slot].len() == len).then(|| self.slots[slot].clone())
    }

    fn clear(&mut self, slot: usize) {
        self.slots[slot] = Vec::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_what_it_has_room_for() {
        let mut shelf = Shelf::new(Box::new(MemoryDisk {
            slots: vec![Vec::new(); 2],
            room: 5,
        }));
        assert!(shelf.put(7, &[1, 2, 3]));
        // No room on the disk, then no slot.
        assert!(!shelf.put(8, &[4, 5, 6]));
        assert!(shelf.put(9, &[4]));
        assert!(!shelf.put(10, &[5]));
        assert_eq!(shelf.get(7), Some(vec![1, 2, 3]));
        assert_eq!(shelf.get(7), Some(vec![1, 2, 3]));
        assert_eq!(shelf.get(8), None);
        // A forgotten one makes room.
        shelf.forget(7);
        assert_eq!(shelf.get(7), None);
        assert!(shelf.put(10, &[5, 6, 7, 8]));
        assert_eq!(shelf.get(9), Some(vec![4]));
        assert_eq!(shelf.get(10), Some(vec![5, 6, 7, 8]));
        // The same region again replaces itself.
        assert!(shelf.put(9, &[1]));
        assert_eq!(shelf.get(9), Some(vec![1]));
    }

    #[test]
    fn streams_chunks_patches_and_clears_on_failure_or_overwrite() {
        let mut shelf = Shelf::new(Box::new(MemoryDisk {
            slots: vec![Vec::new(); 1],
            room: 6,
        }));
        assert!(shelf.put_stream(1, |write_at| {
            assert!(write_at(0, &[0, 0, 10, 20]));
            assert!(write_at(4, &[30, 40]));
            assert!(write_at(0, &[99, 98]));
            Some(6)
        }));
        assert_eq!(shelf.get(1), Some(vec![99, 98, 10, 20, 30, 40]));
        // Overwriting with a shorter stream leaves no tail.
        assert!(shelf.put_stream(1, |write_at| {
            assert!(write_at(0, &[7, 8]));
            Some(2)
        }));
        assert_eq!(shelf.get(1), Some(vec![7, 8]));
        // Over the room limit clears the slot and returns false.
        assert!(!shelf.put_stream(1, |write_at| {
            assert!(write_at(0, &[1, 2, 3, 4]));
            write_at(4, &[5, 6, 7]).then_some(7)
        }));
        assert_eq!(shelf.get(1), None);
    }

    #[test]
    fn without_a_disk_it_keeps_none() {
        let mut shelf = Shelf::default();
        assert_eq!(shelf.slots(), 0);
        assert!(!shelf.put(1, &[1]));
        assert!(!shelf.put_stream(1, |_| Some(1)));
        assert_eq!(shelf.get(1), None);
    }
}
