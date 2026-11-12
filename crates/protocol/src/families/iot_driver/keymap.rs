use crate::key_matrix::MatrixEntry;

pub const GET_KEYMAP_OPCODE: u8 = 0x8A;
pub const SET_KEYMAP_OPCODE: u8 = 0x0A;
pub const GET_FUNCTION_LAYER_OPCODE: u8 = 0x90;
pub const GET_PROFILE_OPCODE: u8 = 0x84;
pub const KEYMAP_PAGE_COUNT: u8 = 8;
pub const ENTRIES_PER_PAGE: usize = 16;
pub const ENTRY_LENGTH: usize = 4;
const ALL_ENTRIES_MARKER: u8 = 0xFF;
const SINGLE_ENTRY_COUNT: u8 = 1;

pub fn build_keymap_read_request(profile: u8, page: u8, layer: u8) -> [u8; 5] {
    [GET_KEYMAP_OPCODE, profile, ALL_ENTRIES_MARKER, page, layer]
}

pub fn build_function_layer_read_request(profile: u8, page: u8) -> [u8; 5] {
    [
        GET_FUNCTION_LAYER_OPCODE,
        profile,
        0,
        ALL_ENTRIES_MARKER,
        page,
    ]
}

pub fn build_key_write(profile: u8, position: u8, entry: MatrixEntry) -> [u8; 12] {
    [
        SET_KEYMAP_OPCODE,
        profile,
        position,
        0,
        0,
        SINGLE_ENTRY_COUNT,
        0,
        0,
        entry.bytes[0],
        entry.bytes[1],
        entry.bytes[2],
        entry.bytes[3],
    ]
}

pub fn decode_keymap_pages(pages: &[Vec<u8>]) -> Vec<MatrixEntry> {
    pages
        .iter()
        .flat_map(|page| page.chunks_exact(ENTRY_LENGTH).take(ENTRIES_PER_PAGE))
        .map(|chunk| MatrixEntry {
            bytes: [chunk[0], chunk[1], chunk[2], chunk[3]],
        })
        .collect()
}

pub fn keyboard_entry(usage: u16) -> MatrixEntry {
    MatrixEntry {
        bytes: [0, 0, usage as u8, 0],
    }
}

pub fn disabled_entry() -> MatrixEntry {
    MatrixEntry {
        bytes: [0, 0, 0, 0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_key_write_captured_from_vendor_application() {
        let body = build_key_write(0, 9, keyboard_entry(0x04));
        assert_eq!(
            body,
            [
                0x0A, 0x00, 0x09, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00
            ]
        );
    }

    #[test]
    fn builds_read_requests_like_vendor_application() {
        assert_eq!(
            build_keymap_read_request(0, 3, 0),
            [0x8A, 0x00, 0xFF, 0x03, 0x00]
        );
        assert_eq!(
            build_function_layer_read_request(1, 5),
            [0x90, 0x01, 0x00, 0xFF, 0x05]
        );
    }

    #[test]
    fn decodes_first_keymap_page_of_ak680_max() {
        let mut page = vec![0u8; 64];
        page[6] = 0x29;
        page[10] = 0x2B;
        let entries = decode_keymap_pages(&[page]);
        assert_eq!(entries.len(), ENTRIES_PER_PAGE);
        assert_eq!(entries[1].usage(), Some(0x29));
        assert_eq!(entries[2].usage(), Some(0x2B));
        assert_eq!(entries[0], disabled_entry());
    }
}
