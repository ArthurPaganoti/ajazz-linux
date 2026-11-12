pub mod keymap;
pub mod lighting;
pub mod magnetism;

use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::error::ProtocolError;
use crate::hidraw::HidrawDevice;
use crate::key_matrix::MatrixEntry;

use keymap::{
    GET_PROFILE_OPCODE, KEYMAP_PAGE_COUNT, build_function_layer_read_request, build_key_write,
    build_keymap_read_request, decode_keymap_pages,
};
use lighting::{LightingSettings, decode_lighting, encode_lighting};
use magnetism::{
    MagnetismProfile, SLOT_COUNT, TravelParameter, build_read_request, build_write_pages,
    decode_key_modes, decode_travel_values, encode_travel_values, key_mode_read_page_count,
    key_mode_type_code, travel_read_page_count,
};

const FEATURE_REPORT_LENGTH: usize = 65;
const COMMAND_BODY_LENGTH: usize = FEATURE_REPORT_LENGTH - 1;
const REPORT_ID: u8 = 0x00;
const SETTLE_DURATION: Duration = Duration::from_millis(30);
const RESPONSE_DELAY: Duration = Duration::from_millis(20);
const COMMIT_SETTLE_DURATION: Duration = Duration::from_millis(400);
const MINIMUM_STATUS_RESPONSE_LENGTH: usize = 8;
const BATTERY_PAYLOAD_INDEX: usize = 1;
const LINK_FLAGS_PAYLOAD_RANGE: std::ops::Range<usize> = 4..7;

const STATUS_POLL_OPCODE: u8 = 0xF7;
const GET_INFORMATION_OPCODE: u8 = 0x8F;
const GET_LIGHTING_OPCODE: u8 = 0x87;
const GET_BATTERY_OPCODE: u8 = 0x83;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumPosition {
    None,
    Byte7,
    Byte8,
}

impl ChecksumPosition {
    fn index(self) -> Option<usize> {
        match self {
            Self::None => None,
            Self::Byte7 => Some(7),
            Self::Byte8 => Some(8),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub battery_percent: Option<u8>,
    pub link_ready: bool,
    pub raw_payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceInformation {
    pub model_identifier: u16,
    pub firmware_version: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargingState {
    Discharging,
    Charging,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryReport {
    pub percent: Option<u8>,
    pub charging_state: ChargingState,
    pub low_battery_threshold: u8,
}

pub struct IotDriverDevice {
    device: HidrawDevice,
}

impl IotDriverDevice {
    pub fn open(control_interface_path: impl AsRef<Path>) -> Result<Self, ProtocolError> {
        Ok(Self {
            device: HidrawDevice::open(control_interface_path)?,
        })
    }

    pub fn query_status(&self) -> Result<StatusReport, ProtocolError> {
        let command = build_command(&[STATUS_POLL_OPCODE], ChecksumPosition::None)?;
        self.device.send_feature_report(&command)?;
        thread::sleep(SETTLE_DURATION);
        let response = self
            .device
            .get_feature_report(REPORT_ID, FEATURE_REPORT_LENGTH)?;
        parse_status_report(&response)
    }

    pub fn query_information(&self) -> Result<DeviceInformation, ProtocolError> {
        let response = self.transact(&[GET_INFORMATION_OPCODE], ChecksumPosition::Byte7)?;
        parse_information(&response)
    }

    pub fn query_battery(&self) -> Result<BatteryReport, ProtocolError> {
        let response = self.transact(&[GET_BATTERY_OPCODE], ChecksumPosition::Byte7)?;
        parse_battery(&response)
    }

    pub fn read_lighting(&self) -> Result<LightingSettings, ProtocolError> {
        let response = self.transact(&[GET_LIGHTING_OPCODE], ChecksumPosition::Byte7)?;
        decode_lighting(&response)
    }

    pub fn write_lighting(&self, settings: &LightingSettings) -> Result<(), ProtocolError> {
        settings.validate().map_err(ProtocolError::InvalidSetting)?;
        let body = encode_lighting(settings);
        self.transact(&body, ChecksumPosition::Byte8)?;
        Ok(())
    }

    pub fn current_profile(&self) -> Result<u8, ProtocolError> {
        let response = self.transact(&[GET_PROFILE_OPCODE], ChecksumPosition::Byte7)?;
        response_field(&response, 1)
    }

    pub fn read_keymap(&self, profile: u8, layer: u8) -> Result<Vec<MatrixEntry>, ProtocolError> {
        let pages = (0..KEYMAP_PAGE_COUNT)
            .map(|page| {
                self.transact_without_echo(
                    &build_keymap_read_request(profile, page, layer),
                    ChecksumPosition::Byte7,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(decode_keymap_pages(&pages))
    }

    pub fn read_function_layer(&self, profile: u8) -> Result<Vec<MatrixEntry>, ProtocolError> {
        let pages = (0..KEYMAP_PAGE_COUNT)
            .map(|page| {
                self.transact_without_echo(
                    &build_function_layer_read_request(profile, page),
                    ChecksumPosition::Byte7,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(decode_keymap_pages(&pages))
    }

    pub fn write_key(
        &self,
        profile: u8,
        position: usize,
        entry: MatrixEntry,
    ) -> Result<(), ProtocolError> {
        let position = u8::try_from(position).map_err(|_| {
            ProtocolError::InvalidSetting(format!("key position {position} is out of range"))
        })?;
        self.transact_without_echo(
            &build_key_write(profile, position, entry),
            ChecksumPosition::Byte7,
        )?;
        thread::sleep(SETTLE_DURATION);
        Ok(())
    }

    pub fn wait_until_saved(&self) {
        thread::sleep(COMMIT_SETTLE_DURATION);
    }

    pub fn read_magnetism_profile(&self) -> Result<MagnetismProfile, ProtocolError> {
        Ok(MagnetismProfile {
            actuation: self.read_travel_values(TravelParameter::Actuation)?,
            release: self.read_travel_values(TravelParameter::Release)?,
            rapid_trigger_press: self.read_travel_values(TravelParameter::RapidTriggerPress)?,
            rapid_trigger_release: self.read_travel_values(TravelParameter::RapidTriggerRelease)?,
            dead_zone: self.read_travel_values(TravelParameter::DeadZone)?,
            key_modes: self.read_key_modes()?,
        })
    }

    pub fn write_magnetism_profile(&self, profile: &MagnetismProfile) -> Result<(), ProtocolError> {
        let lengths_are_valid = TravelParameter::ALL
            .iter()
            .all(|parameter| profile.travel_values(*parameter).len() == SLOT_COUNT)
            && profile.key_modes.len() == SLOT_COUNT;
        if !lengths_are_valid {
            return Err(ProtocolError::InvalidSetting(format!(
                "magnetism profile must have {SLOT_COUNT} values per parameter"
            )));
        }
        self.write_pages(key_mode_type_code(), &profile.key_modes, false)?;
        for (index, parameter) in TravelParameter::ALL.iter().enumerate() {
            let is_last_parameter = index + 1 == TravelParameter::ALL.len();
            let payload = encode_travel_values(profile.travel_values(*parameter));
            self.write_pages(parameter.type_code(), &payload, is_last_parameter)?;
        }
        thread::sleep(COMMIT_SETTLE_DURATION);
        Ok(())
    }

    fn read_travel_values(&self, parameter: TravelParameter) -> Result<Vec<u16>, ProtocolError> {
        let pages = self.read_pages(parameter.type_code(), travel_read_page_count())?;
        Ok(decode_travel_values(&pages))
    }

    fn read_key_modes(&self) -> Result<Vec<u8>, ProtocolError> {
        let pages = self.read_pages(key_mode_type_code(), key_mode_read_page_count())?;
        Ok(decode_key_modes(&pages))
    }

    fn read_pages(&self, type_code: u8, page_count: usize) -> Result<Vec<Vec<u8>>, ProtocolError> {
        (0..page_count)
            .map(|page| {
                self.transact_without_echo(
                    &build_read_request(type_code, page as u8),
                    ChecksumPosition::Byte7,
                )
            })
            .collect()
    }

    fn write_pages(
        &self,
        type_code: u8,
        payload: &[u8],
        commit_on_last_page: bool,
    ) -> Result<(), ProtocolError> {
        for page in build_write_pages(type_code, payload, commit_on_last_page) {
            self.transact_without_echo(&page, ChecksumPosition::Byte7)?;
        }
        Ok(())
    }

    fn transact_without_echo(
        &self,
        body: &[u8],
        checksum_position: ChecksumPosition,
    ) -> Result<Vec<u8>, ProtocolError> {
        let command = build_command(body, checksum_position)?;
        self.device.send_feature_report(&command)?;
        thread::sleep(RESPONSE_DELAY);
        let response = self
            .device
            .get_feature_report(REPORT_ID, FEATURE_REPORT_LENGTH)?;
        Ok(response.get(1..).unwrap_or_default().to_vec())
    }

    fn transact(
        &self,
        body: &[u8],
        checksum_position: ChecksumPosition,
    ) -> Result<Vec<u8>, ProtocolError> {
        let command = build_command(body, checksum_position)?;
        self.device.send_feature_report(&command)?;
        thread::sleep(RESPONSE_DELAY);
        let response = self
            .device
            .get_feature_report(REPORT_ID, FEATURE_REPORT_LENGTH)?;
        let response_body = response.get(1..).unwrap_or_default().to_vec();
        if response_body.first() != body.first() {
            return Err(ProtocolError::UnexpectedResponse(format!(
                "expected echo of opcode {:#04x}, received {:02x?}",
                body[0],
                response_body.iter().take(8).collect::<Vec<_>>()
            )));
        }
        Ok(response_body)
    }
}

pub fn build_command(
    body: &[u8],
    checksum_position: ChecksumPosition,
) -> Result<[u8; FEATURE_REPORT_LENGTH], ProtocolError> {
    if body.is_empty() || body.len() > COMMAND_BODY_LENGTH {
        return Err(ProtocolError::ReportTooLarge {
            length: body.len(),
            maximum: COMMAND_BODY_LENGTH,
        });
    }
    let mut command = [0u8; FEATURE_REPORT_LENGTH];
    command[0] = REPORT_ID;
    command[1..1 + body.len()].copy_from_slice(body);
    if let Some(checksum_index) = checksum_position.index() {
        let covered_bytes = &command[1..1 + checksum_index];
        command[1 + checksum_index] = calculate_checksum(covered_bytes);
    }
    Ok(command)
}

pub fn calculate_checksum(covered_bytes: &[u8]) -> u8 {
    let sum = covered_bytes
        .iter()
        .fold(0u8, |accumulated, byte| accumulated.wrapping_add(*byte));
    0xFF - sum
}

pub fn parse_status_report(response: &[u8]) -> Result<StatusReport, ProtocolError> {
    if response.len() < MINIMUM_STATUS_RESPONSE_LENGTH {
        return Err(ProtocolError::UnexpectedResponse(format!(
            "status report has {} bytes, expected at least {}",
            response.len(),
            MINIMUM_STATUS_RESPONSE_LENGTH
        )));
    }
    let payload = &response[1..];
    let battery_value = payload[BATTERY_PAYLOAD_INDEX];
    let battery_percent = (1..=100).contains(&battery_value).then_some(battery_value);
    let link_ready = payload[LINK_FLAGS_PAYLOAD_RANGE]
        .iter()
        .any(|flag| *flag != 0);

    Ok(StatusReport {
        battery_percent,
        link_ready,
        raw_payload: payload.to_vec(),
    })
}

fn response_field(response_body: &[u8], index: usize) -> Result<u8, ProtocolError> {
    response_body
        .get(index)
        .copied()
        .ok_or_else(|| ProtocolError::UnexpectedResponse("response is too short".to_owned()))
}

pub fn parse_information(response_body: &[u8]) -> Result<DeviceInformation, ProtocolError> {
    Ok(DeviceInformation {
        model_identifier: u16::from_le_bytes([
            response_field(response_body, 1)?,
            response_field(response_body, 2)?,
        ]),
        firmware_version: u16::from_le_bytes([
            response_field(response_body, 7)?,
            response_field(response_body, 8)?,
        ]),
    })
}

pub fn parse_battery(response_body: &[u8]) -> Result<BatteryReport, ProtocolError> {
    let charging_state = match response_field(response_body, 2)? {
        1 => ChargingState::Charging,
        2 => ChargingState::Full,
        _ => ChargingState::Discharging,
    };
    Ok(BatteryReport {
        percent: Some(response_field(response_body, 1)?)
            .filter(|percent| (1..=100).contains(percent)),
        charging_state,
        low_battery_threshold: response_field(response_body, 3)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_information_request_with_checksum_at_byte_seven() {
        let command = build_command(&[GET_INFORMATION_OPCODE], ChecksumPosition::Byte7).unwrap();
        assert_eq!(
            &command[..9],
            &[0x00, 0x8F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x70]
        );
    }

    #[test]
    fn builds_lighting_command_captured_from_vendor_application() {
        let body = [0x07, 0x01, 0x04, 0x04, 0x07, 0xFF, 0x00, 0x00];
        let command = build_command(&body, ChecksumPosition::Byte8).unwrap();
        assert_eq!(
            &command[1..10],
            &[0x07, 0x01, 0x04, 0x04, 0x07, 0xFF, 0x00, 0x00, 0xE9]
        );
    }

    #[test]
    fn checksums_match_captured_vendor_commands() {
        assert_eq!(calculate_checksum(&[0x1D, 0x03, 0, 0, 0, 0, 0]), 0xDF);
        assert_eq!(calculate_checksum(&[0x8A, 0x00, 0xFF, 0x01, 0, 0, 0]), 0x75);
        assert_eq!(
            calculate_checksum(&[0x07, 0x01, 0x04, 0x04, 0x08, 0xB4, 0xB4, 0xB4]),
            0xCB
        );
    }

    #[test]
    fn status_poll_has_no_checksum() {
        let command = build_command(&[STATUS_POLL_OPCODE], ChecksumPosition::None).unwrap();
        assert_eq!(command[1], STATUS_POLL_OPCODE);
        assert!(command[2..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn rejects_empty_and_oversized_bodies() {
        assert!(build_command(&[], ChecksumPosition::None).is_err());
        assert!(build_command(&[0u8; 65], ChecksumPosition::None).is_err());
    }

    #[test]
    fn parses_information_from_ak680_max() {
        let response = [0x8F, 0x20, 0x09, 0, 0, 0, 0, 0x17, 0x03, 0];
        let information = parse_information(&response).unwrap();
        assert_eq!(information.model_identifier, 2336);
        assert_eq!(information.firmware_version, 0x0317);
    }

    #[test]
    fn parses_battery_report() {
        let battery = parse_battery(&[0x83, 0x55, 0x01, 0x14]).unwrap();
        assert_eq!(battery.percent, Some(85));
        assert_eq!(
            parse_battery(&[0x83, 0x00, 0x01, 0x00]).unwrap().percent,
            None
        );
        assert_eq!(battery.charging_state, ChargingState::Charging);
        assert_eq!(battery.low_battery_threshold, 20);
        assert!(parse_battery(&[0x83]).is_err());
    }

    #[test]
    fn parses_status_observed_on_receiver_3151_502b() {
        let mut response = vec![0u8; FEATURE_REPORT_LENGTH];
        response[1..8].copy_from_slice(&[0x01, 0x63, 0x00, 0x00, 0x01, 0x01, 0x01]);
        let status = parse_status_report(&response).unwrap();
        assert_eq!(status.battery_percent, Some(99));
        assert!(status.link_ready);
    }

    #[test]
    fn reports_unknown_battery_when_link_is_down() {
        let response = vec![0u8; FEATURE_REPORT_LENGTH];
        let status = parse_status_report(&response).unwrap();
        assert_eq!(status.battery_percent, None);
        assert!(!status.link_ready);
    }

    #[test]
    fn rejects_short_status_response() {
        assert!(parse_status_report(&[0x00, 0x01]).is_err());
    }
}
