//! Verified external tables shared by the desktop and web shells. The game
//! publishes the whole set together before calling any consumer. Tests and
//! standalone examples can also read their compile-time fixtures.

use std::borrow::Cow;

/// A fetched table: its path under `data/`, its size and its SHA-256 (hex).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
    pub path: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    /// Kept in Time Fly Data at [`TABLES_REVISION`], not in this repository.
    pub data_repo: bool,
    /// Whether the globe can't do without it (`data/globe_tables.txt`). The web game starts once
    /// these are in, and the rest come while the player looks around ([`all_in`]).
    pub for_globe: bool,
}

include!(concat!(env!("OUT_DIR"), "/tables.rs"));

/// The tables the game loads from files, in `data/fetched_tables.txt`'s
/// order, as this build pins them.
pub fn fetched_tables() -> &'static [Table] {
    TABLES
}

/// [`fetched_tables`] as the game loaded them: an installed game may have newer ones than its
/// build's ([`TableBatch::of`]).
pub fn tables_in_use() -> &'static [Table] {
    INSTALLED.get().map_or(TABLES, |installed| installed.tables)
}

/// Why a fetched table was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum InstallError {
    /// Not in `data/fetched_tables.txt`.
    Unknown(String),
    /// Publishing an incomplete batch names its first missing table.
    Missing(&'static str),
    /// Its size or hash isn't the pinned one: a different deploy's table.
    Mismatch { path: String },
}

impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(path) => write!(f, "missing table {path}"),
            Self::Unknown(path) => write!(f, "{path} is not a fetched table"),
            Self::Mismatch { path } => write!(f, "{path} is not the version this build expects"),
        }
    }
}

impl std::error::Error for InstallError {}

/// Published once, indexed in manifest order.
static INSTALLED: std::sync::OnceLock<InstalledTables> = std::sync::OnceLock::new();

/// The tables with [`Table::for_globe`], where they were published before the rest.
static GLOBE_SET: std::sync::OnceLock<InstalledTables> = std::sync::OnceLock::new();

/// Proof that every table in this build's manifest has been verified and published.
#[derive(Debug)]
pub struct InstalledTables {
    tables: &'static [Table],
    /// None for a table that has yet to come, in [`GLOBE_SET`] only.
    bytes: Vec<Option<&'static [u8]>>,
}

impl InstalledTables {
    pub fn get(&self, path: &str) -> Option<&'static [u8]> {
        index_of(path).and_then(|k| self.bytes[k])
    }
}

/// Proof that the globe's tables have been verified and published ([`TableBatch::publish_globe`]).
#[derive(Clone, Copy, Debug)]
pub struct GlobeTables(());

/// Whether every table can be read. Only the web game runs before that: it opens on the globe,
/// which reads its own tables alone ([`Table::for_globe`]), and makes no region until the others
/// have come.
pub fn all_in() -> bool {
    INSTALLED.get().is_some() || GLOBE_SET.get().is_none()
}

/// One loader's unpublished tables. Failed and concurrent attempts are isolated.
pub struct TableBatch {
    tables: &'static [Table],
    bytes: Vec<Option<Cow<'static, [u8]>>>,
}

impl Default for TableBatch {
    fn default() -> Self {
        Self::empty(TABLES)
    }
}

fn index_of(path: &str) -> Option<usize> {
    TABLES.iter().position(|t| t.path == path)
}

/// A table whose path, length and SHA-256 matched its pin.
pub struct VerifiedTable {
    index: usize,
    bytes: Vec<u8>,
}

/// Verify `bytes` against `table`'s size and SHA-256, releasing spare capacity.
pub fn verify(table: &Table, bytes: Vec<u8>) -> Result<VerifiedTable, InstallError> {
    let sha256 = crate::sha256::sha256_hex(&bytes);
    verify_hashed(table, bytes, &sha256)
}

/// [`verify`] for bytes whose SHA-256 (hex) the caller has worked out: a browser does it beside
/// the page's own thread.
pub fn verify_hashed(
    table: &Table,
    mut bytes: Vec<u8>,
    sha256: &str,
) -> Result<VerifiedTable, InstallError> {
    let path = || table.path.to_owned();
    let index = index_of(table.path).ok_or_else(|| InstallError::Unknown(path()))?;
    if bytes.len() as u64 != table.bytes || sha256 != table.sha256 {
        return Err(InstallError::Mismatch { path: path() });
    }
    bytes.shrink_to_fit();
    Ok(VerifiedTable { index, bytes })
}

impl TableBatch {
    fn empty(tables: &'static [Table]) -> Self {
        Self {
            tables,
            bytes: vec![None; tables.len()],
        }
    }

    /// For other versions of the build's tables: all of them, in its order. None if `tables` are
    /// not that.
    pub fn of(tables: &'static [Table]) -> Option<Self> {
        let paths = |tables: &'static [Table]| tables.iter().map(|t| t.path);
        paths(tables).eq(paths(TABLES)).then(|| Self::empty(tables))
    }

    /// Insert a table already verified by [`verify`].
    pub fn insert_verified(&mut self, verified: VerifiedTable) {
        self.bytes[verified.index] = Some(Cow::Owned(verified.bytes));
    }

    /// Accept only the bytes pinned for this path. The table is kept for the
    /// whole game, so spare capacity from reading it (a read grows its buffer by doubling, up
    /// to twice the table) is given back.
    pub fn insert(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), InstallError> {
        let index = index_of(path).ok_or_else(|| InstallError::Unknown(path.to_owned()))?;
        self.insert_verified(verify(&self.tables[index], bytes)?);
        Ok(())
    }

    fn missing(&self, wanted: impl Fn(&Table) -> bool) -> Option<InstallError> {
        let mut slots = self.bytes.iter().zip(self.tables);
        slots
            .find(|(slot, table)| slot.is_none() && wanted(table))
            .map(|(_, table)| InstallError::Missing(table.path))
    }

    /// Publishes what of the batch is here, once the globe's tables are. The batch goes on with
    /// the rest until [`Self::publish`].
    pub fn publish_globe(&mut self) -> Result<GlobeTables, InstallError> {
        if let Some(missing) = self.missing(|t| t.for_globe) {
            return Err(missing);
        }
        GLOBE_SET.get_or_init(|| InstalledTables {
            tables: self.tables,
            bytes: self.bytes.iter_mut().map(keep).collect(),
        });
        Ok(GlobeTables(()))
    }

    /// A repeated successful load reuses the identical set already published.
    pub fn publish(mut self) -> Result<&'static InstalledTables, InstallError> {
        if let Some(missing) = self.missing(|_| true) {
            return Err(missing);
        }
        Ok(INSTALLED.get_or_init(|| InstalledTables {
            tables: self.tables,
            bytes: self.bytes.iter_mut().map(keep).collect(),
        }))
    }
}

/// The slot's table for good: a published set lives as long as the game.
fn keep(slot: &mut Option<Cow<'static, [u8]>>) -> Option<&'static [u8]> {
    let bytes: &'static [u8] = match slot.take()? {
        Cow::Borrowed(kept) => kept,
        Cow::Owned(bytes) => Vec::leak(bytes),
    };
    *slot = Some(Cow::Borrowed(bytes));
    Some(bytes)
}

/// A complete set is available only after successful publication.
pub fn installed_tables() -> Option<&'static InstalledTables> {
    INSTALLED.get()
}

/// The table at `path`, which must be in the build's manifest. It is looked up at each call, so a
/// caller keeps what it makes of it; for the core's own, see `packed_bytes!`.
pub fn bytes(path: &'static str) -> &'static [u8] {
    if let Some(tables) = installed_tables() {
        return tables.get(path).expect("table in the build manifest");
    }
    if let Some(tables) = GLOBE_SET.get() {
        return tables
            .get(path)
            .unwrap_or_else(|| panic!("{path} is read before it came: is it one of the globe's?"));
    }
    #[cfg(all(feature = "test-tables", not(target_arch = "wasm32")))]
    {
        assert!(index_of(path).is_some(), "{path} is not a fetched table");
        crate::testkit::test_table(path)
    }
    #[cfg(not(all(feature = "test-tables", not(target_arch = "wasm32"))))]
    panic!("the game starts with a complete table set")
}

/// Gives a text table when asked, for lists of tables that are only read once installed.
pub type Text = fn() -> &'static str;

/// [`bytes`] of a table that is text.
pub fn text(path: &'static str) -> &'static str {
    std::str::from_utf8(bytes(path)).expect("a text table is UTF-8")
}

/// Resolve once per call site. Some callers read the coast mask in a hot loop.
macro_rules! packed_bytes {
    ($table:literal) => {{
        static AT: std::sync::OnceLock<&'static [u8]> = std::sync::OnceLock::new();
        *AT.get_or_init(|| $crate::packed::bytes($table))
    }};
}
pub(crate) use packed_bytes;

macro_rules! packed_text {
    ($table:literal) => {{
        static TEXT: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
        *TEXT.get_or_init(|| {
            std::str::from_utf8($crate::packed::packed_bytes!($table))
                .expect("a JSON table is UTF-8")
        })
    }};
}
pub(crate) use packed_text;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_table_reads_as_its_source() {
        assert_eq!(
            packed_text!("culture/chronology.json"),
            include_str!("../../../data/culture/chronology.json")
        );
        assert_eq!(
            packed_bytes!("hydrology/ridged_steps.bin"),
            include_bytes!("../../../data/hydrology/ridged_steps.bin")
        );
    }

    #[test]
    fn a_table_reuses_the_same_text() {
        let first: *const str = packed_text_of_regions();
        assert!(std::ptr::eq(first, packed_text_of_regions()));
    }

    fn packed_text_of_regions() -> &'static str {
        packed_text!("culture/regions.json")
    }

    #[test]
    fn the_list_names_each_table_once_with_its_size() {
        for (k, t) in TABLES.iter().enumerate() {
            assert_eq!(index_of(t.path), Some(k), "{} listed twice", t.path);
            let on_disk = std::fs::metadata(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../data")
                    .join(t.path),
            )
            .unwrap();
            assert_eq!(on_disk.len(), t.bytes, "{}", t.path);
        }
        assert!(
            TABLES
                .iter()
                .any(|t| t.path == "hydrology/rivers_hybrid.json")
        );
    }

    #[test]
    fn a_batch_can_be_of_newer_tables_but_not_of_others() {
        let path = "culture/chronology.json";
        let newer = b"newer".to_vec();
        let mut tables = TABLES.to_vec();
        let table = tables.iter_mut().find(|t| t.path == path).unwrap();
        table.bytes = newer.len() as u64;
        table.sha256 = Box::leak(crate::sha256::sha256_hex(&newer).into_boxed_str());
        let tables: &'static [Table] = Vec::leak(tables);
        let mut batch = TableBatch::of(tables).expect("the build's tables");
        assert_eq!(batch.insert(path, newer.clone()), Ok(()));
        assert!(TableBatch::default().insert(path, newer).is_err());
        assert!(TableBatch::of(&tables[1..]).is_none());
        let reversed: Vec<_> = tables.iter().rev().copied().collect();
        assert!(TableBatch::of(Vec::leak(reversed)).is_none());
    }

    #[test]
    fn install_takes_only_this_builds_tables() {
        let mut batch = TableBatch::default();
        let path = "culture/chronology.json";
        let good = include_bytes!("../../../data/culture/chronology.json").to_vec();
        let mut stale = good.clone();
        stale[0] ^= 1;
        assert_eq!(
            batch.insert(path, stale),
            Err(InstallError::Mismatch {
                path: path.to_owned()
            })
        );
        assert_eq!(
            batch.insert(path, good[1..].to_vec()),
            Err(InstallError::Mismatch {
                path: path.to_owned()
            })
        );
        assert_eq!(
            batch.insert("culture/nowhere.json", good.clone()),
            Err(InstallError::Unknown("culture/nowhere.json".to_owned()))
        );
        let mut roomy = Vec::with_capacity(good.len() * 2);
        roomy.extend_from_slice(&good);
        assert_eq!(batch.insert(path, roomy), Ok(()));
        let kept = batch.bytes[index_of(path).unwrap()].as_ref().unwrap();
        let Cow::Owned(kept) = kept else {
            panic!("published too early")
        };
        assert_eq!(kept.capacity(), good.len(), "spare capacity kept");
        assert!(matches!(batch.publish(), Err(InstallError::Missing(_))));
    }
}
