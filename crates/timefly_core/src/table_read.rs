//! Why a shipped table was refused, and in which row: the one error of the core's table readers.
//! A reader names a [`Fault`]; [`Fault::at`] and [`ReadError::within`] add the place.

use std::borrow::Cow;
use std::fmt::{self, Display, Formatter};
use std::io::Read;

use serde_json::Value;

/// A table's reader refused it.
#[derive(Debug)]
pub struct ReadError {
    /// The row, outermost first (`modern[3]: areas[0]`), where one is at fault.
    row: Option<String>,
    fault: Fault,
}

/// What is wrong with a table.
#[derive(Debug)]
pub enum Fault {
    /// The document is not JSON, or not in the table's shape.
    Json(serde_json::Error),
    /// A compressed body does not inflate.
    Inflate(std::io::Error),
    /// The bytes are not this kind of file (its magic or header is wrong).
    Header(&'static str),
    /// A file of another version.
    Version { found: u32, expected: u32 },
    /// The file ends before byte `at` is read.
    Truncated { at: usize },
    /// The file's length is not what its header promises.
    Length { found: usize, expected: usize },
    /// A field is absent or not of its type.
    Missing(&'static str),
    /// A field names something there is none of.
    Unknown { field: &'static str, name: String },
    /// A place off the globe, or a box that is not one.
    Place(String),
    /// Rows or values out of their order.
    Order(&'static str),
    /// An id listed twice.
    Duplicate,
    /// Two tables, or two parts of one, that disagree.
    Mismatch(String),
    /// A value breaks a rule of the table's own.
    Rule(Cow<'static, str>),
}

impl Fault {
    /// This fault in `row`.
    pub fn at(self, row: impl Display) -> ReadError {
        ReadError::from(self).within(row)
    }

    /// A broken rule, in words.
    pub fn rule(what: impl Into<Cow<'static, str>>) -> Fault {
        Fault::Rule(what.into())
    }

    /// A body that does not inflate.
    pub fn inflate(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Fault {
        Fault::Inflate(std::io::Error::other(error))
    }
}

/// Hard cap on inflated table frames so corrupt or hostile data cannot allocate unboundedly.
const MAX_INFLATED_BYTES: usize = 256 << 20;

/// Decompresses a zstd frame reading at most `limit + 1` bytes.
fn inflated_capped(frame: &[u8], limit: usize) -> Result<Vec<u8>, Fault> {
    let mut decoder = ruzstd::decoding::StreamingDecoder::new(frame)
        .map_err(|e| Fault::inflate(e.to_string()))?;
    let mut raw = Vec::new();
    let cap = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    (&mut decoder)
        .take(cap)
        .read_to_end(&mut raw)
        .map_err(Fault::Inflate)?;
    Ok(raw)
}

/// The bytes of a zstd frame, bounded by [`MAX_INFLATED_BYTES`].
pub fn inflated(frame: &[u8]) -> Result<Vec<u8>, Fault> {
    let raw = inflated_capped(frame, MAX_INFLATED_BYTES)?;
    if raw.len() > MAX_INFLATED_BYTES {
        return Err(Fault::rule("zstd frame exceeds size limit"));
    }
    Ok(raw)
}

/// The inflated rows of a packed table: its four-byte `magic`, a u32 row count and a zstd frame
/// of that many rows of `N` bytes.
pub fn packed_rows<const N: usize>(
    bytes: &[u8],
    magic: &'static str,
) -> Result<Vec<[u8; N]>, Fault> {
    let body = bytes
        .strip_prefix(magic.as_bytes())
        .and_then(|b| b.split_first_chunk::<4>());
    let Some((count, frame)) = body else {
        return Err(Fault::Header(magic));
    };
    let expected = (u32::from_le_bytes(*count) as usize)
        .checked_mul(N)
        .ok_or_else(|| Fault::rule("packed row count overflow"))?;
    if expected > MAX_INFLATED_BYTES {
        return Err(Fault::rule("packed table exceeds size limit"));
    }
    let raw = inflated_capped(frame, expected)?;
    if raw.len() != expected {
        return Err(Fault::Length {
            found: raw.len(),
            expected,
        });
    }
    Ok(raw.as_chunks::<N>().0.to_vec())
}

/// The text field `key` of the object `v`.
pub fn text<'a>(v: &'a Value, key: &'static str) -> Result<&'a str, Fault> {
    v[key].as_str().ok_or(Fault::Missing(key))
}

/// The finite number field `key` of the object `v`.
pub fn number(v: &Value, key: &'static str) -> Result<f64, Fault> {
    v[key]
        .as_f64()
        .filter(|x| x.is_finite())
        .ok_or(Fault::Missing(key))
}

/// The flag `key` of the object `v`: `false` where it is left out, a fault where it holds
/// anything but `true` or `false`.
pub fn flag(v: &Value, key: &'static str) -> Result<bool, Fault> {
    match v.get(key) {
        None => Ok(false),
        Some(b) => b.as_bool().ok_or(Fault::Missing(key)),
    }
}

/// Refuses an object with a field none of `fields` names: a misspelt optional field would
/// otherwise read as left out.
pub fn only_fields(v: &Value, fields: &[&str]) -> Result<(), Fault> {
    let mut found = v.as_object().into_iter().flat_map(|o| o.keys());
    match found.find(|k| !fields.contains(&k.as_str())) {
        Some(name) => Err(Fault::Unknown {
            field: "field",
            name: name.clone(),
        }),
        None => Ok(()),
    }
}

/// The list field `key` of the object `v`.
pub fn list<'a>(v: &'a Value, key: &'static str) -> Result<&'a [Value], Fault> {
    v[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or(Fault::Missing(key))
}

/// `rows` read one by one, a fault named by its row (`what` and its index).
pub fn rows<R, T>(
    what: &str,
    rows: impl IntoIterator<Item = R>,
    read: impl Fn(R) -> Result<T, Fault>,
) -> Result<Vec<T>, ReadError> {
    rows.into_iter()
        .enumerate()
        .map(|(k, row)| read(row).map_err(|f| f.at(format_args!("{what} {k}"))))
        .collect()
}

impl ReadError {
    /// What is wrong.
    pub fn fault(&self) -> &Fault {
        &self.fault
    }

    /// The row at fault, if the fault has one.
    pub fn row(&self) -> Option<&str> {
        self.row.as_deref()
    }

    /// The same error inside `row`, which holds the row it names.
    pub fn within(self, row: impl Display) -> ReadError {
        let row = match self.row {
            Some(inner) => format!("{row}: {inner}"),
            None => row.to_string(),
        };
        ReadError {
            row: Some(row),
            ..self
        }
    }
}

impl From<Fault> for ReadError {
    fn from(fault: Fault) -> ReadError {
        ReadError { row: None, fault }
    }
}

impl From<serde_json::Error> for ReadError {
    fn from(error: serde_json::Error) -> ReadError {
        Fault::Json(error).into()
    }
}

impl Display for Fault {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Json(e) => write!(f, "{e}"),
            Fault::Inflate(e) => write!(f, "zstd: {e}"),
            Fault::Header(kind) => write!(f, "not a {kind} file (bad magic or header)"),
            Fault::Version { found, expected } => {
                write!(f, "version {found}, expected {expected}")
            }
            Fault::Truncated { at } => write!(f, "truncated at byte {at}"),
            Fault::Length { found, expected } => {
                write!(f, "{found} bytes, expected {expected}")
            }
            Fault::Missing(field) => write!(f, "no valid \"{field}\""),
            Fault::Unknown { field, name } => write!(f, "unknown {field} {name:?}"),
            Fault::Place(what) => write!(f, "{what} is off the globe"),
            Fault::Order(what) => write!(f, "{what} out of order"),
            Fault::Duplicate => f.write_str("listed twice"),
            Fault::Mismatch(what) => f.write_str(what),
            Fault::Rule(what) => f.write_str(what),
        }
    }
}

impl Display for ReadError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if let Some(row) = &self.row {
            write!(f, "{row}: ")?;
        }
        write!(f, "{}", self.fault)
    }
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        std::error::Error::source(&self.fault)
    }
}

impl std::error::Error for Fault {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Fault::Json(e) => Some(e),
            Fault::Inflate(e) => Some(e),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_names_its_row_from_the_outside_in() {
        let error = Fault::Missing("name")
            .at(format_args!("areas[{}]", 0))
            .within("modern[3]");
        assert_eq!(error.row(), Some("modern[3]: areas[0]"));
        assert!(matches!(error.fault(), Fault::Missing("name")));
        assert_eq!(error.to_string(), "modern[3]: areas[0]: no valid \"name\"");
        let bare = ReadError::from(serde_json::from_str::<u8>("x").unwrap_err());
        assert!(bare.row().is_none() && std::error::Error::source(&bare).is_some());
    }

    #[test]
    fn every_fault_says_what_is_wrong() {
        let json = serde_json::from_str::<u8>("x").unwrap_err();
        let json_text = json.to_string();
        let faults = [
            (Fault::Json(json), json_text.as_str()),
            (Fault::inflate("bad frame"), "zstd: bad frame"),
            (
                Fault::Header("lakes"),
                "not a lakes file (bad magic or header)",
            ),
            (
                Fault::Version {
                    found: 1,
                    expected: 2,
                },
                "version 1, expected 2",
            ),
            (Fault::Truncated { at: 7 }, "truncated at byte 7"),
            (
                Fault::Length {
                    found: 3,
                    expected: 4,
                },
                "3 bytes, expected 4",
            ),
            (Fault::Missing("name"), "no valid \"name\""),
            (
                Fault::Unknown {
                    field: "kind",
                    name: "pond".into(),
                },
                "unknown kind \"pond\"",
            ),
            (Fault::Place("the box".into()), "the box is off the globe"),
            (Fault::Order("years"), "years out of order"),
            (Fault::Duplicate, "listed twice"),
            (Fault::Mismatch("two sizes".into()), "two sizes"),
            (Fault::rule("too wide"), "too wide"),
        ];
        for (fault, text) in faults {
            assert_eq!(fault.to_string(), text);
        }
    }

    fn raw_zstd_frame(payload: &[u8]) -> Vec<u8> {
        let mut frame = vec![0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x00];
        let header = ((payload.len() as u32) << 3) | 1; // last_block = 1, raw block = 0
        frame.extend_from_slice(&header.to_le_bytes()[..3]);
        frame.extend_from_slice(payload);
        frame
    }

    #[test]
    fn packed_rows_round_trips_and_caps_decompression() {
        let mut bytes = b"TST1".to_vec();
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&raw_zstd_frame(&[1, 2, 3, 4, 5, 6, 7, 8]));
        let rows = packed_rows::<4>(&bytes, "TST1").unwrap();
        assert_eq!(rows, vec![[1, 2, 3, 4], [5, 6, 7, 8]]);

        // Frame larger than expected row count stops reading at expected + 1.
        let mut oversized = b"TST1".to_vec();
        oversized.extend_from_slice(&1u32.to_le_bytes());
        oversized.extend_from_slice(&raw_zstd_frame(&[0; 16]));
        assert!(matches!(
            packed_rows::<4>(&oversized, "TST1"),
            Err(Fault::Length {
                found: 5,
                expected: 4
            })
        ));

        // Huge count is rejected before decompression.
        let mut huge = b"TST1".to_vec();
        huge.extend_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(
            packed_rows::<16>(&huge, "TST1"),
            Err(Fault::Rule(_))
        ));
    }
}
