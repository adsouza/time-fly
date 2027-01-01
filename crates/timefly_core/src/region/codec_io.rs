//! Little-endian byte reader/writer primitives shared by [`super::grid_codec`] and the
//! region sub-layers (`fine_shore`, `falls_ground`), kept separate so those layers do not
//! import `grid_codec` back.

use bevy_math::DVec3;

/// Why bytes could not be read as a region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GridDecodeError {
    /// Not a region at all, or one written by another format version.
    Header,
    /// The bytes ended before the region did.
    Truncated,
    /// A tag or count that no region writes.
    Invalid(&'static str),
    /// Bytes were left over after the region.
    Trailing(usize),
}

impl std::fmt::Display for GridDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Header => f.write_str("not a region of this format version"),
            Self::Truncated => f.write_str("the region's bytes end early"),
            Self::Invalid(what) => write!(f, "invalid {what} in the region's bytes"),
            Self::Trailing(n) => write!(f, "{n} bytes left over after the region"),
        }
    }
}

impl std::error::Error for GridDecodeError {}

/// Little-endian writing.
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn len(&mut self, n: usize) {
        self.u32(u32::try_from(n).expect("a region list fits in u32"));
    }
    pub fn str(&mut self, s: &str) {
        self.len(s.len());
        self.0.extend_from_slice(s.as_bytes());
    }
    pub(crate) fn dvec3(&mut self, v: DVec3) {
        self.f64(v.x);
        self.f64(v.y);
        self.f64(v.z);
    }
    pub(crate) fn f32s(&mut self, v: &[f32]) {
        self.len(v.len());
        self.0.reserve(v.len() * 4);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    pub fn bytes(&mut self, v: &[u8]) {
        self.len(v.len());
        self.0.extend_from_slice(v);
    }
    pub(crate) fn quads(&mut self, v: &[[u8; 4]]) {
        self.len(v.len());
        self.0.reserve(v.len() * 4);
        for q in v {
            self.0.extend_from_slice(q);
        }
    }
    pub(crate) fn u16s<const N: usize>(&mut self, v: &[[u16; N]]) {
        self.len(v.len());
        self.0.reserve(v.len() * 2 * N);
        for q in v {
            for x in q {
                self.0.extend_from_slice(&x.to_le_bytes());
            }
        }
    }
    pub(crate) fn u32s(&mut self, v: &[u32]) {
        self.len(v.len());
        self.0.reserve(v.len() * 4);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
    pub(crate) fn u64s(&mut self, v: &[u64]) {
        self.len(v.len());
        self.0.reserve(v.len() * 8);
        for x in v {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
    }
}

/// Little-endian reading, refusing to run past the end.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], GridDecodeError> {
        let end = self.at.checked_add(n).ok_or(GridDecodeError::Truncated)?;
        let s = self
            .bytes
            .get(self.at..end)
            .ok_or(GridDecodeError::Truncated)?;
        self.at = end;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], GridDecodeError> {
        Ok(self.take(N)?.try_into().expect("took N bytes"))
    }
    pub fn u8(&mut self) -> Result<u8, GridDecodeError> {
        Ok(self.take(1)?[0])
    }
    pub fn u32(&mut self) -> Result<u32, GridDecodeError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    pub fn f32(&mut self) -> Result<f32, GridDecodeError> {
        Ok(f32::from_le_bytes(self.array()?))
    }
    /// `N` floats in a row.
    pub fn floats<const N: usize>(&mut self) -> Result<[f32; N], GridDecodeError> {
        let mut out = [0.0; N];
        for v in &mut out {
            *v = self.f32()?;
        }
        Ok(out)
    }
    pub fn u64(&mut self) -> Result<u64, GridDecodeError> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    pub fn f64(&mut self) -> Result<f64, GridDecodeError> {
        Ok(f64::from_le_bytes(self.array()?))
    }
    /// A list's length, checked against what is left at `each` bytes an entry.
    pub fn len(&mut self, each: usize) -> Result<usize, GridDecodeError> {
        let n = self.u32()? as usize;
        if n.saturating_mul(each) > self.bytes.len() - self.at {
            return Err(GridDecodeError::Truncated);
        }
        Ok(n)
    }
    pub fn string(&mut self) -> Result<String, GridDecodeError> {
        let n = self.len(1)?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| GridDecodeError::Invalid("text"))
    }
    pub(crate) fn dvec3(&mut self) -> Result<DVec3, GridDecodeError> {
        Ok(DVec3::new(self.f64()?, self.f64()?, self.f64()?))
    }
    pub(crate) fn f32s(&mut self) -> Result<Vec<f32>, GridDecodeError> {
        let n = self.len(4)?;
        Ok(self
            .take(n * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect())
    }
    pub fn bytes(&mut self) -> Result<Vec<u8>, GridDecodeError> {
        let n = self.len(1)?;
        Ok(self.take(n)?.to_vec())
    }
    pub(crate) fn quads(&mut self) -> Result<Vec<[u8; 4]>, GridDecodeError> {
        let n = self.len(4)?;
        Ok(self.take(n * 4)?.as_chunks::<4>().0.to_vec())
    }
    pub(crate) fn u16s<const N: usize>(&mut self) -> Result<Vec<[u16; N]>, GridDecodeError> {
        let n = self.len(2 * N)?;
        Ok(self
            .take(n * 2 * N)?
            .chunks_exact(2 * N)
            .map(|c| std::array::from_fn(|i| u16::from_le_bytes([c[2 * i], c[2 * i + 1]])))
            .collect())
    }
    pub(crate) fn u32s(&mut self) -> Result<Vec<u32>, GridDecodeError> {
        let n = self.len(4)?;
        Ok(self
            .take(n * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect())
    }
    pub(crate) fn u64s(&mut self) -> Result<Vec<u64>, GridDecodeError> {
        let n = self.len(8)?;
        Ok(self
            .take(n * 8)?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| u64::from_le_bytes(*c))
            .collect())
    }
    pub fn rest(&self) -> usize {
        self.bytes.len() - self.at
    }
}
