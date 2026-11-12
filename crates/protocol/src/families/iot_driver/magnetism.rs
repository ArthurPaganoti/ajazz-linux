use std::fmt;
use std::str::FromStr;

use crate::error::ProtocolError;

pub const GET_MAGNETISM_OPCODE: u8 = 0xE5;
pub const SET_MAGNETISM_OPCODE: u8 = 0x65;
pub const SLOT_COUNT: usize = 128;
pub const READ_PAGE_LENGTH: usize = 64;
pub const WRITE_PAGE_LENGTH: usize = 56;
pub const WRITE_HEADER_LENGTH: usize = 8;
pub const END_MARKER: u16 = 0xFFFF;
const ARRAY_FLAG: u8 = 0x01;
const KEY_MODE_TYPE: u8 = 7;
const RAPID_TRIGGER_FLAG: u8 = 0x80;
const KEY_MODE_MASK: u8 = 0x7F;

pub const MINIMUM_ACTUATION_HUNDREDTHS: u16 = 10;
pub const MAXIMUM_ACTUATION_HUNDREDTHS: u16 = 340;
pub const MINIMUM_RAPID_TRIGGER_HUNDREDTHS: u16 = 1;
pub const MAXIMUM_RAPID_TRIGGER_HUNDREDTHS: u16 = 200;
pub const MAXIMUM_DEAD_ZONE_HUNDREDTHS: u16 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelParameter {
    Actuation,
    Release,
    RapidTriggerPress,
    RapidTriggerRelease,
    DeadZone,
}

impl TravelParameter {
    pub const ALL: [TravelParameter; 5] = [
        Self::Actuation,
        Self::Release,
        Self::RapidTriggerPress,
        Self::RapidTriggerRelease,
        Self::DeadZone,
    ];

    pub fn type_code(self) -> u8 {
        match self {
            Self::Actuation => 0,
            Self::Release => 1,
            Self::RapidTriggerPress => 2,
            Self::RapidTriggerRelease => 3,
            Self::DeadZone => 6,
        }
    }

    pub fn allowed_range(self) -> (u16, u16) {
        match self {
            Self::Actuation | Self::Release => {
                (MINIMUM_ACTUATION_HUNDREDTHS, MAXIMUM_ACTUATION_HUNDREDTHS)
            }
            Self::RapidTriggerPress | Self::RapidTriggerRelease => (
                MINIMUM_RAPID_TRIGGER_HUNDREDTHS,
                MAXIMUM_RAPID_TRIGGER_HUNDREDTHS,
            ),
            Self::DeadZone => (0, MAXIMUM_DEAD_ZONE_HUNDREDTHS),
        }
    }

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Actuation => "actuation",
            Self::Release => "release",
            Self::RapidTriggerPress => "rapid-trigger-press",
            Self::RapidTriggerRelease => "rapid-trigger-release",
            Self::DeadZone => "dead-zone",
        }
    }

    pub fn validate(self, hundredths_of_millimeter: u16) -> Result<(), ProtocolError> {
        let (minimum, maximum) = self.allowed_range();
        if (minimum..=maximum).contains(&hundredths_of_millimeter) {
            return Ok(());
        }
        Err(ProtocolError::InvalidSetting(format!(
            "{} must be between {} and {} millimeters",
            self.identifier(),
            format_millimeters(minimum),
            format_millimeters(maximum)
        )))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyMode {
    Normal,
    DynamicKeystroke,
    ModTap,
    ToggleHold,
    ToggleDots,
    GamepadKey,
    SnapTap,
    Unknown(u8),
}

impl KeyMode {
    pub fn code(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::DynamicKeystroke => 2,
            Self::ModTap => 3,
            Self::ToggleHold => 4,
            Self::ToggleDots => 5,
            Self::GamepadKey => 6,
            Self::SnapTap => 7,
            Self::Unknown(code) => code,
        }
    }

    pub fn from_code(code: u8) -> Self {
        match code {
            0 => Self::Normal,
            2 => Self::DynamicKeystroke,
            3 => Self::ModTap,
            4 => Self::ToggleHold,
            5 => Self::ToggleDots,
            6 => Self::GamepadKey,
            7 => Self::SnapTap,
            other => Self::Unknown(other),
        }
    }

    pub fn identifier(self) -> String {
        match self {
            Self::Normal => "normal".to_owned(),
            Self::DynamicKeystroke => "dynamic-keystroke".to_owned(),
            Self::ModTap => "mod-tap".to_owned(),
            Self::ToggleHold => "toggle-hold".to_owned(),
            Self::ToggleDots => "toggle-dots".to_owned(),
            Self::GamepadKey => "gamepad-key".to_owned(),
            Self::SnapTap => "snap-tap".to_owned(),
            Self::Unknown(code) => format!("unknown-{code}"),
        }
    }
}

impl fmt::Display for KeyMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.identifier())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyModeSetting {
    pub mode: KeyMode,
    pub rapid_trigger: bool,
}

impl KeyModeSetting {
    pub fn from_byte(byte: u8) -> Self {
        Self {
            mode: KeyMode::from_code(byte & KEY_MODE_MASK),
            rapid_trigger: byte & RAPID_TRIGGER_FLAG != 0,
        }
    }

    pub fn to_byte(self) -> u8 {
        let flag = if self.rapid_trigger {
            RAPID_TRIGGER_FLAG
        } else {
            0
        };
        (self.mode.code() & KEY_MODE_MASK) | flag
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MagnetismProfile {
    pub actuation: Vec<u16>,
    pub release: Vec<u16>,
    pub rapid_trigger_press: Vec<u16>,
    pub rapid_trigger_release: Vec<u16>,
    pub dead_zone: Vec<u16>,
    pub key_modes: Vec<u8>,
}

impl MagnetismProfile {
    pub fn travel_values(&self, parameter: TravelParameter) -> &Vec<u16> {
        match parameter {
            TravelParameter::Actuation => &self.actuation,
            TravelParameter::Release => &self.release,
            TravelParameter::RapidTriggerPress => &self.rapid_trigger_press,
            TravelParameter::RapidTriggerRelease => &self.rapid_trigger_release,
            TravelParameter::DeadZone => &self.dead_zone,
        }
    }

    pub fn travel_values_mut(&mut self, parameter: TravelParameter) -> &mut Vec<u16> {
        match parameter {
            TravelParameter::Actuation => &mut self.actuation,
            TravelParameter::Release => &mut self.release,
            TravelParameter::RapidTriggerPress => &mut self.rapid_trigger_press,
            TravelParameter::RapidTriggerRelease => &mut self.rapid_trigger_release,
            TravelParameter::DeadZone => &mut self.dead_zone,
        }
    }

    pub fn key_mode(&self, position: usize) -> Option<KeyModeSetting> {
        self.key_modes
            .get(position)
            .map(|byte| KeyModeSetting::from_byte(*byte))
    }
}

pub fn key_mode_type_code() -> u8 {
    KEY_MODE_TYPE
}

pub fn travel_read_page_count() -> usize {
    SLOT_COUNT * 2 / READ_PAGE_LENGTH
}

pub fn key_mode_read_page_count() -> usize {
    SLOT_COUNT / READ_PAGE_LENGTH
}

pub fn build_read_request(type_code: u8, page: u8) -> [u8; 4] {
    [GET_MAGNETISM_OPCODE, type_code, ARRAY_FLAG, page]
}

pub fn build_write_pages(type_code: u8, payload: &[u8], commit_on_last_page: bool) -> Vec<Vec<u8>> {
    let page_count = payload.len().div_ceil(WRITE_PAGE_LENGTH);
    payload
        .chunks(WRITE_PAGE_LENGTH)
        .enumerate()
        .map(|(page, chunk)| {
            let is_last_page = page + 1 == page_count;
            let commit_flag = u8::from(commit_on_last_page && is_last_page);
            let mut body = vec![
                SET_MAGNETISM_OPCODE,
                type_code,
                ARRAY_FLAG,
                page as u8,
                commit_flag,
                0,
                0,
                0,
            ];
            body.extend_from_slice(chunk);
            body
        })
        .collect()
}

pub fn decode_travel_values(pages: &[Vec<u8>]) -> Vec<u16> {
    pages
        .iter()
        .flat_map(|page| page.chunks_exact(2))
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take(SLOT_COUNT)
        .collect()
}

pub fn encode_travel_values(values: &[u16]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

pub fn decode_key_modes(pages: &[Vec<u8>]) -> Vec<u8> {
    pages.iter().flatten().copied().take(SLOT_COUNT).collect()
}

pub fn format_millimeters(hundredths_of_millimeter: u16) -> String {
    format!("{:.2}", f64::from(hundredths_of_millimeter) / 100.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Millimeters(pub u16);

impl FromStr for Millimeters {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let value: f64 =
            text.trim().trim_end_matches("mm").parse().map_err(|_| {
                format!("invalid distance `{text}`, expected millimeters such as 1.2")
            })?;
        if !(0.0..=10.0).contains(&value) {
            return Err(format!("distance `{text}` is out of range"));
        }
        Ok(Self((value * 100.0).round() as u16))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_read_request_like_vendor_application() {
        assert_eq!(build_read_request(0, 3), [0xE5, 0x00, 0x01, 0x03]);
    }

    #[test]
    fn splits_travel_values_into_five_write_pages_like_vendor_application() {
        let mut values = vec![200u16; SLOT_COUNT];
        values[126] = END_MARKER;
        values[127] = END_MARKER;
        let pages = build_write_pages(0, &encode_travel_values(&values), true);
        assert_eq!(pages.len(), 5);
        assert_eq!(&pages[0][..8], &[0x65, 0x00, 0x01, 0x00, 0x00, 0, 0, 0]);
        assert_eq!(&pages[0][8..10], &[0xC8, 0x00]);
        assert_eq!(pages[0].len(), WRITE_HEADER_LENGTH + WRITE_PAGE_LENGTH);
        assert_eq!(pages[4][4], 1);
        assert_eq!(&pages[4][pages[4].len() - 4..], &[0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn decodes_travel_pages_captured_from_ak680_max() {
        let mut first_page = vec![0u8; READ_PAGE_LENGTH];
        for pair in first_page.chunks_exact_mut(2) {
            pair.copy_from_slice(&200u16.to_le_bytes());
        }
        first_page[18..20].copy_from_slice(&300u16.to_le_bytes());
        let pages = vec![first_page; travel_read_page_count()];
        let values = decode_travel_values(&pages);
        assert_eq!(values.len(), SLOT_COUNT);
        assert_eq!(values[9], 300);
        assert_eq!(values[10], 200);
    }

    #[test]
    fn key_mode_byte_round_trips_with_rapid_trigger_flag() {
        let setting = KeyModeSetting {
            mode: KeyMode::SnapTap,
            rapid_trigger: true,
        };
        assert_eq!(setting.to_byte(), 0x87);
        assert_eq!(KeyModeSetting::from_byte(0x87), setting);
        assert_eq!(KeyModeSetting::from_byte(0x00).mode, KeyMode::Normal);
    }

    #[test]
    fn parses_millimeters_and_validates_ranges() {
        assert_eq!("1.2".parse::<Millimeters>().unwrap(), Millimeters(120));
        assert_eq!("0.05mm".parse::<Millimeters>().unwrap(), Millimeters(5));
        assert!("abc".parse::<Millimeters>().is_err());
        assert!(TravelParameter::Actuation.validate(120).is_ok());
        assert!(TravelParameter::Actuation.validate(400).is_err());
        assert!(TravelParameter::DeadZone.validate(0).is_ok());
        assert!(TravelParameter::RapidTriggerPress.validate(0).is_err());
    }
}
