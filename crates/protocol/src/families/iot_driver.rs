use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::error::ProtocolError;
use crate::hidraw::HidrawDevice;

const FEATURE_REPORT_LENGTH: usize = 65;
const REPORT_ID: u8 = 0x00;
const STATUS_POLL_OPCODE: u8 = 0xF7;
const SETTLE_DURATION: Duration = Duration::from_millis(30);
const MINIMUM_STATUS_RESPONSE_LENGTH: usize = 8;
const BATTERY_PAYLOAD_INDEX: usize = 1;
const LINK_FLAGS_PAYLOAD_RANGE: std::ops::Range<usize> = 4..7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub battery_percent: Option<u8>,
    pub link_ready: bool,
    pub raw_payload: Vec<u8>,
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
        self.send_command(STATUS_POLL_OPCODE, &[])?;
        thread::sleep(SETTLE_DURATION);
        let response = self
            .device
            .get_feature_report(REPORT_ID, FEATURE_REPORT_LENGTH)?;
        parse_status_report(&response)
    }

    fn send_command(&self, opcode: u8, payload: &[u8]) -> Result<(), ProtocolError> {
        let command = build_command(opcode, payload)?;
        self.device.send_feature_report(&command)
    }
}

pub fn build_command(
    opcode: u8,
    payload: &[u8],
) -> Result<[u8; FEATURE_REPORT_LENGTH], ProtocolError> {
    let maximum_payload_length = FEATURE_REPORT_LENGTH - 2;
    if payload.len() > maximum_payload_length {
        return Err(ProtocolError::ReportTooLarge {
            length: payload.len(),
            maximum: maximum_payload_length,
        });
    }
    let mut command = [0u8; FEATURE_REPORT_LENGTH];
    command[0] = REPORT_ID;
    command[1] = opcode;
    command[2..2 + payload.len()].copy_from_slice(payload);
    Ok(command)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_status_poll_command() {
        let command = build_command(STATUS_POLL_OPCODE, &[]).unwrap();
        assert_eq!(command.len(), FEATURE_REPORT_LENGTH);
        assert_eq!(command[0], REPORT_ID);
        assert_eq!(command[1], STATUS_POLL_OPCODE);
        assert!(command[2..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn rejects_oversized_payload() {
        assert!(build_command(0x01, &[0u8; 64]).is_err());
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
    fn rejects_short_response() {
        assert!(parse_status_report(&[0x00, 0x01]).is_err());
    }
}
