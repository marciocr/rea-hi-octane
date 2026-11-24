//! Minimal read-only ISO9660 reader for identifying and extracting
//! files from a CD image without external tools or temporary files.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

const SECTOR_SIZE: u64 = 2048;
const PVD_SECTOR: u64 = 16;

/// Reads a single file from an ISO9660 image by `/` or `\` separated path
/// (case-insensitive, ignoring `;1` version suffixes).
pub fn read_file(iso_path: &Path, target: &str) -> io::Result<Vec<u8>> {
    let mut file = File::open(iso_path)?;
    read_file_from(&mut file, target)
}

/// Same as [`read_file`], over any seekable reader (used in tests).
pub fn read_file_from<R: Read + Seek>(reader: &mut R, target: &str) -> io::Result<Vec<u8>> {
    let components: Vec<&str> = target
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .collect();
    if components.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty path inside ISO9660 image",
        ));
    }

    let root = find_root_record(reader)?;
    let mut current = root;
    for (idx, part) in components.iter().enumerate() {
        let is_last = idx + 1 == components.len();
        let entries = read_dir_entries(reader, current.extent, current.size)?;
        let found = entries
            .into_iter()
            .find(|e| e.name.eq_ignore_ascii_case(part) && e.is_dir != is_last)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("'{target}' not found in ISO9660 image"),
                )
            })?;
        current = found;
    }

    let mut data = vec![0u8; current.size as usize];
    reader.seek(SeekFrom::Start(u64::from(current.extent) * SECTOR_SIZE))?;
    reader.read_exact(&mut data)?;
    Ok(data)
}

#[derive(Debug, Clone)]
struct DirEntry {
    extent: u32,
    size: u32,
    is_dir: bool,
    name: String,
}

fn find_root_record<R: Read + Seek>(reader: &mut R) -> io::Result<DirEntry> {
    let mut sector = [0u8; SECTOR_SIZE as usize];
    for idx in 0..32u64 {
        reader.seek(SeekFrom::Start((PVD_SECTOR + idx) * SECTOR_SIZE))?;
        reader.read_exact(&mut sector)?;
        if &sector[1..6] != b"CD001" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not a valid ISO9660 image (missing CD001 signature)",
            ));
        }
        let vol_type = sector[0];
        if vol_type == 1 {
            // Root directory record is at offset 156 (length 34 bytes).
            let rec = &sector[156..190];
            let extent = u32::from_le_bytes([rec[2], rec[3], rec[4], rec[5]]);
            let size = u32::from_le_bytes([rec[10], rec[11], rec[12], rec[13]]);
            return Ok(DirEntry {
                extent,
                size,
                is_dir: true,
                name: String::new(),
            });
        }
        if vol_type == 255 {
            break;
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "ISO9660 Primary Volume Descriptor not found",
    ))
}

fn read_dir_entries<R: Read + Seek>(
    reader: &mut R,
    extent: u32,
    size: u32,
) -> io::Result<Vec<DirEntry>> {
    let mut buf = vec![0u8; size as usize];
    reader.seek(SeekFrom::Start(u64::from(extent) * SECTOR_SIZE))?;
    reader.read_exact(&mut buf)?;

    let mut entries = Vec::new();
    let mut pos = 0usize;
    while pos < buf.len() {
        let len = buf[pos] as usize;
        if len == 0 {
            // Padding to end of current 2048-byte sector.
            let next_sector = ((pos / SECTOR_SIZE as usize) + 1) * SECTOR_SIZE as usize;
            if next_sector >= buf.len() {
                break;
            }
            pos = next_sector;
            continue;
        }
        if pos + len > buf.len() || len < 33 {
            break;
        }
        let rec = &buf[pos..pos + len];
        let entry_extent = u32::from_le_bytes([rec[2], rec[3], rec[4], rec[5]]);
        let entry_size = u32::from_le_bytes([rec[10], rec[11], rec[12], rec[13]]);
        let flags = rec[25];
        let is_dir = (flags & 0x02) != 0;
        let id_len = rec[32] as usize;
        if 33 + id_len <= len {
            let raw_id = &rec[33..33 + id_len];
            // Skip '.' (0x00) and '..' (0x01) records.
            if raw_id != [0x00] && raw_id != [0x01] {
                let raw_name = String::from_utf8_lossy(raw_id);
                let name = raw_name
                    .split(';')
                    .next()
                    .unwrap_or(&raw_name)
                    .trim_end_matches('.')
                    .to_owned();
                entries.push(DirEntry {
                    extent: entry_extent,
                    size: entry_size,
                    is_dir,
                    name,
                });
            }
        }
        pos += len;
    }
    Ok(entries)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Cursor;

    /// Builds a minimal synthetic ISO9660 image containing `EXEC/HIOCTANE.EXE`.
    pub(crate) fn synthetic_iso(exe_bytes: &[u8]) -> Vec<u8> {
        let total_sectors = 22usize;
        let mut img = vec![0u8; total_sectors * SECTOR_SIZE as usize];

        let put_dir_record = |buf: &mut [u8], extent: u32, size: u32, is_dir: bool, name: &[u8]| {
            let len = 33 + name.len() + usize::from(name.len().is_multiple_of(2));
            buf[0] = len as u8;
            buf[2..6].copy_from_slice(&extent.to_le_bytes());
            buf[10..14].copy_from_slice(&size.to_le_bytes());
            buf[25] = if is_dir { 0x02 } else { 0x00 };
            buf[32] = name.len() as u8;
            buf[33..33 + name.len()].copy_from_slice(name);
            len
        };

        // Sector 16: Primary Volume Descriptor.
        let pvd = &mut img[16 * 2048..17 * 2048];
        pvd[0] = 1;
        pvd[1..6].copy_from_slice(b"CD001");
        pvd[6] = 1;
        put_dir_record(&mut pvd[156..190], 18, 2048, true, &[0x00]);

        // Sector 17: Volume Descriptor Set Terminator.
        let term = &mut img[17 * 2048..18 * 2048];
        term[0] = 255;
        term[1..6].copy_from_slice(b"CD001");
        term[6] = 1;

        // Sector 18: Root directory containing EXEC.
        let root_dir = &mut img[18 * 2048..19 * 2048];
        let mut off = put_dir_record(root_dir, 18, 2048, true, &[0x00]);
        off += put_dir_record(&mut root_dir[off..], 18, 2048, true, &[0x01]);
        put_dir_record(&mut root_dir[off..], 19, 2048, true, b"EXEC");

        // Sector 19: EXEC directory containing HIOCTANE.EXE;1.
        let exec_dir = &mut img[19 * 2048..20 * 2048];
        let mut off = put_dir_record(exec_dir, 19, 2048, true, &[0x00]);
        off += put_dir_record(&mut exec_dir[off..], 18, 2048, true, &[0x01]);
        put_dir_record(
            &mut exec_dir[off..],
            20,
            exe_bytes.len() as u32,
            false,
            b"HIOCTANE.EXE;1",
        );

        // Sector 20: File contents.
        img[20 * 2048..20 * 2048 + exe_bytes.len()].copy_from_slice(exe_bytes);
        img
    }

    #[test]
    fn reads_file_from_synthetic_iso_ignoring_case_and_version() {
        let payload = b"MZ-synthetic-hioctane";
        let iso = synthetic_iso(payload);
        let mut cur = Cursor::new(&iso);
        assert_eq!(
            read_file_from(&mut cur, "EXEC/HIOCTANE.EXE").unwrap(),
            payload
        );
        assert_eq!(
            read_file_from(&mut cur, "exec\\hioctane.exe").unwrap(),
            payload
        );
    }

    #[test]
    fn missing_file_or_bad_image_returns_error() {
        let iso = synthetic_iso(b"abc");
        let mut cur = Cursor::new(&iso);
        assert!(read_file_from(&mut cur, "EXEC/MISSING.EXE").is_err());

        let bad = vec![0u8; 20 * 2048];
        let mut bad_cur = Cursor::new(&bad);
        assert!(read_file_from(&mut bad_cur, "EXEC/HIOCTANE.EXE").is_err());
    }
}
