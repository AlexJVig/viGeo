//! The TIFF container: the header, the first image directory and tag values.
//!
//! Written from the TIFF 6.0 specification. Only classic TIFF is read.
//! BigTIFF is refused.

use std::io::{Read, Seek, SeekFrom};

use crate::Error;

// Field types, from section 2 of the specification.
const BYTE: u16 = 1;
const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const DOUBLE: u16 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ByteOrder {
    Little,
    Big,
}

impl ByteOrder {
    fn u16(self, b: [u8; 2]) -> u16 {
        match self {
            ByteOrder::Little => u16::from_le_bytes(b),
            ByteOrder::Big => u16::from_be_bytes(b),
        }
    }

    fn u32(self, b: [u8; 4]) -> u32 {
        match self {
            ByteOrder::Little => u32::from_le_bytes(b),
            ByteOrder::Big => u32::from_be_bytes(b),
        }
    }

    fn f64(self, b: [u8; 8]) -> f64 {
        match self {
            ByteOrder::Little => f64::from_le_bytes(b),
            ByteOrder::Big => f64::from_be_bytes(b),
        }
    }
}

/// One 12-byte directory entry. `value` is the entry's last four bytes: the
/// value itself when it fits, otherwise the offset of the value.
struct Entry {
    tag: u16,
    field_type: u16,
    count: u32,
    value: [u8; 4],
}

/// An open TIFF file with its first image directory.
pub(crate) struct Tiff<R> {
    reader: R,
    order: ByteOrder,
    len: u64,
    entries: Vec<Entry>,
}

impl<R: Read + Seek> Tiff<R> {
    pub(crate) fn open(mut reader: R) -> Result<Self, Error> {
        let len = reader.seek(SeekFrom::End(0))?;
        reader.seek(SeekFrom::Start(0))?;

        let mut header = [0u8; 8];
        reader.read_exact(&mut header).map_err(|_| not_a_tiff())?;
        let order = match &header[..2] {
            b"II" => ByteOrder::Little,
            b"MM" => ByteOrder::Big,
            _ => return Err(not_a_tiff()),
        };
        match order.u16([header[2], header[3]]) {
            42 => {}
            43 => return Err(Error::Unsupported("BigTIFF files are not read".to_string())),
            _ => return Err(not_a_tiff()),
        }
        let ifd_offset = u64::from(order.u32([header[4], header[5], header[6], header[7]]));

        // The directory: a count, then that many 12-byte entries.
        if ifd_offset + 2 > len {
            return Err(Error::Malformed(
                "the image directory lies outside the file".to_string(),
            ));
        }
        reader.seek(SeekFrom::Start(ifd_offset))?;
        let mut count = [0u8; 2];
        reader.read_exact(&mut count)?;
        let count = usize::from(order.u16(count));
        if ifd_offset + 2 + (count as u64) * 12 > len {
            return Err(Error::Malformed(
                "the image directory runs past the end of the file".to_string(),
            ));
        }
        let mut raw = vec![0u8; count * 12];
        reader.read_exact(&mut raw)?;
        let entries = raw
            .as_chunks::<12>()
            .0
            .iter()
            .map(|e| Entry {
                tag: order.u16([e[0], e[1]]),
                field_type: order.u16([e[2], e[3]]),
                count: order.u32([e[4], e[5], e[6], e[7]]),
                value: [e[8], e[9], e[10], e[11]],
            })
            .collect();

        Ok(Tiff {
            reader,
            order,
            len,
            entries,
        })
    }

    pub(crate) fn has(&self, tag: u16) -> bool {
        self.entries.iter().any(|e| e.tag == tag)
    }

    /// How many values a tag has, as its entry says.
    pub(crate) fn count(&self, tag: u16) -> Option<u32> {
        self.entries.iter().find(|e| e.tag == tag).map(|e| e.count)
    }

    /// The raw bytes of a tag's first values, `most` of them at most, and its
    /// field type. Where the values lie, and that all of them lie inside the
    /// file, goes by the entry's whole count.
    fn data(&mut self, tag: u16, most: u32) -> Result<Option<(u16, Vec<u8>)>, Error> {
        let Some(entry) = self.entries.iter().find(|e| e.tag == tag) else {
            return Ok(None);
        };
        let size: u64 = match entry.field_type {
            BYTE | ASCII => 1,
            SHORT => 2,
            LONG => 4,
            DOUBLE => 8,
            other => {
                return Err(Error::Unsupported(format!(
                    "tag {tag} has field type {other}, which is not read"
                )));
            }
        };
        let field_type = entry.field_type;
        let total = size * u64::from(entry.count);
        let wanted = size * u64::from(entry.count.min(most));
        if total <= 4 {
            return Ok(Some((field_type, entry.value[..wanted as usize].to_vec())));
        }
        let offset = u64::from(self.order.u32(entry.value));
        if offset + total > self.len {
            return Err(Error::Malformed(format!(
                "the value of tag {tag} lies outside the file"
            )));
        }
        // The entry's count is the file's word, and can be damaged. The read
        // takes memory for the values that are wanted only, which are never
        // more than the file holds.
        let mut bytes = vec![0u8; wanted as usize];
        self.reader.seek(SeekFrom::Start(offset))?;
        self.reader.read_exact(&mut bytes)?;
        Ok(Some((field_type, bytes)))
    }

    /// A tag holding unsigned whole numbers: BYTE, SHORT or LONG. The other
    /// reads below take the first `most` values too.
    pub(crate) fn unsigned(&mut self, tag: u16, most: u32) -> Result<Option<Vec<u32>>, Error> {
        let Some((field_type, bytes)) = self.data(tag, most)? else {
            return Ok(None);
        };
        let order = self.order;
        let values = match field_type {
            BYTE => bytes.iter().map(|b| u32::from(*b)).collect(),
            SHORT => bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u32::from(order.u16(*b)))
                .collect(),
            LONG => bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| order.u32(*b))
                .collect(),
            other => return Err(wrong_type(tag, other, "a whole number")),
        };
        Ok(Some(values))
    }

    /// A tag that must hold SHORT values.
    pub(crate) fn shorts(&mut self, tag: u16, most: u32) -> Result<Option<Vec<u16>>, Error> {
        let Some((field_type, bytes)) = self.data(tag, most)? else {
            return Ok(None);
        };
        if field_type != SHORT {
            return Err(wrong_type(tag, field_type, "SHORT"));
        }
        let order = self.order;
        Ok(Some(
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| order.u16(*b))
                .collect(),
        ))
    }

    /// A tag that must hold DOUBLE values.
    pub(crate) fn doubles(&mut self, tag: u16, most: u32) -> Result<Option<Vec<f64>>, Error> {
        let Some((field_type, bytes)) = self.data(tag, most)? else {
            return Ok(None);
        };
        if field_type != DOUBLE {
            return Err(wrong_type(tag, field_type, "DOUBLE"));
        }
        let order = self.order;
        Ok(Some(
            bytes
                .as_chunks::<8>()
                .0
                .iter()
                .map(|b| order.f64(*b))
                .collect(),
        ))
    }

    /// A tag that must hold ASCII text. The bytes are returned as stored.
    pub(crate) fn ascii(&mut self, tag: u16, most: u32) -> Result<Option<Vec<u8>>, Error> {
        let Some((field_type, bytes)) = self.data(tag, most)? else {
            return Ok(None);
        };
        if field_type != ASCII {
            return Err(wrong_type(tag, field_type, "ASCII"));
        }
        Ok(Some(bytes))
    }

    /// The first value of a whole-number tag, or `default` when the tag is
    /// absent.
    pub(crate) fn first(&mut self, tag: u16, default: u32) -> Result<u32, Error> {
        match self.unsigned(tag, 1)? {
            None => Ok(default),
            Some(values) => values
                .first()
                .copied()
                .ok_or_else(|| Error::Malformed(format!("tag {tag} is empty"))),
        }
    }

    /// The first value of a whole-number tag that must be present.
    pub(crate) fn required(&mut self, tag: u16, name: &str) -> Result<u32, Error> {
        if !self.has(tag) {
            return Err(Error::Malformed(format!("the {name} tag is missing")));
        }
        self.first(tag, 0)
    }

    /// Gives back the reader and the file's length.
    pub(crate) fn into_parts(self) -> (R, u64) {
        (self.reader, self.len)
    }
}

fn not_a_tiff() -> Error {
    Error::Malformed("this is not a TIFF file".to_string())
}

fn wrong_type(tag: u16, found: u16, wanted: &str) -> Error {
    Error::Malformed(format!(
        "tag {tag} has field type {found}, but {wanted} is expected"
    ))
}
