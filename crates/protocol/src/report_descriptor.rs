const LONG_ITEM_PREFIX: u8 = 0xFE;
const ITEM_TAG_AND_TYPE_MASK: u8 = 0xFC;
const ITEM_SIZE_MASK: u8 = 0x03;
const USAGE_PAGE_ITEM: u8 = 0x04;
const USAGE_ITEM: u8 = 0x08;
const COLLECTION_ITEM: u8 = 0xA0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopLevelUsage {
    pub usage_page: u16,
    pub usage: u16,
}

pub fn parse_top_level_usage(descriptor: &[u8]) -> Option<TopLevelUsage> {
    let mut position = 0;
    let mut usage_page = None;
    let mut usage = None;

    while position < descriptor.len() {
        let prefix = descriptor[position];

        if prefix == LONG_ITEM_PREFIX {
            let long_data_size = *descriptor.get(position + 1)? as usize;
            position += 3 + long_data_size;
            continue;
        }

        let data_size = match prefix & ITEM_SIZE_MASK {
            3 => 4,
            size => size as usize,
        };
        let data_start = position + 1;
        let data_end = data_start + data_size;
        let data = descriptor.get(data_start..data_end)?;
        let value = data.iter().rev().fold(0u32, |accumulated, byte| {
            (accumulated << 8) | u32::from(*byte)
        });

        match prefix & ITEM_TAG_AND_TYPE_MASK {
            USAGE_PAGE_ITEM => usage_page = Some(value as u16),
            USAGE_ITEM if data_size == 4 => {
                usage_page = Some((value >> 16) as u16);
                usage = Some(value as u16);
            }
            USAGE_ITEM => usage = Some(value as u16),
            COLLECTION_ITEM => {
                return Some(TopLevelUsage {
                    usage_page: usage_page?,
                    usage: usage?,
                });
            }
            _ => {}
        }

        position = data_end;
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn parses_vendor_control_collection() {
        let descriptor = decode_hex("06ffff0902a10109021580257f95407508b102c0");
        assert_eq!(
            parse_top_level_usage(&descriptor),
            Some(TopLevelUsage {
                usage_page: 0xFFFF,
                usage: 0x02
            })
        );
    }

    #[test]
    fn parses_boot_keyboard_collection() {
        let descriptor = decode_hex("05010906a1010508150025011901290575019505910295039101c0");
        assert_eq!(
            parse_top_level_usage(&descriptor),
            Some(TopLevelUsage {
                usage_page: 0x01,
                usage: 0x06
            })
        );
    }

    #[test]
    fn returns_none_for_truncated_descriptor() {
        assert_eq!(parse_top_level_usage(&[0x06, 0xFF]), None);
        assert_eq!(parse_top_level_usage(&[]), None);
    }
}
