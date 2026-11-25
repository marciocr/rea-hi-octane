//! Binary byte patches for `HIOCTANE.EXE`, applied only to the private
//! runtime copy after verifying the exact build by SHA-256.

use rea_launcher::patch::{self, PatchError, Site};

/// Patches `HIOCTANE.EXE` (1995 6-track CD edition) to boot directly into
/// VESA 640×480 SVGA mode (`ScreenMode = 8`, VESA `0x101`) instead of
/// 320×200 VGA (`ScreenMode = 1`).
pub const SVGA_START_SITES: &[Site<'static>] = &[
    Site {
        name: "startup ScreenMode = 8 (640x480 SVGA)",
        offset: 0x35485,
        expected: &[0xba, 0x01, 0x00, 0x00, 0x00],
        patched: &[0xba, 0x08, 0x00, 0x00, 0x00],
    },
    Site {
        name: "startup player ScreenMode = 8 (640x480 SVGA)",
        offset: 0x354a4,
        expected: &[0x66, 0xc7, 0x84, 0x02, 0x10, 0x27, 0x02, 0x00, 0x01, 0x00],
        patched: &[0x66, 0xc7, 0x84, 0x02, 0x10, 0x27, 0x02, 0x00, 0x08, 0x00],
    },
];

/// Applies [`SVGA_START_SITES`] to `bytes` in place (all-or-nothing, idempotent).
pub fn apply_svga_start(bytes: &mut [u8]) -> Result<usize, PatchError> {
    patch::apply(bytes, SVGA_START_SITES)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_exe() -> Vec<u8> {
        let mut buf = vec![0u8; 0x36000];
        for site in SVGA_START_SITES {
            buf[site.offset..site.offset + site.expected.len()].copy_from_slice(site.expected);
        }
        buf
    }

    #[test]
    fn applies_svga_patch_and_is_idempotent() {
        let mut buf = synthetic_exe();
        assert_eq!(apply_svga_start(&mut buf).unwrap(), 2);
        for site in SVGA_START_SITES {
            assert_eq!(
                &buf[site.offset..site.offset + site.patched.len()],
                site.patched
            );
        }
        // Second application is a no-op (already patched).
        assert_eq!(apply_svga_start(&mut buf).unwrap(), 0);
    }

    #[test]
    fn refuses_mismatched_bytes_without_partial_writes() {
        let mut buf = synthetic_exe();
        buf[SVGA_START_SITES[1].offset] = 0xff;
        let before = buf.clone();
        assert!(apply_svga_start(&mut buf).is_err());
        assert_eq!(buf, before);
    }
}
