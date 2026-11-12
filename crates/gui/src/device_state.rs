use std::path::PathBuf;

use ajazz_protocol::families::iot_driver::lighting::LightingSettings;
use ajazz_protocol::families::iot_driver::magnetism::MagnetismProfile;
use ajazz_protocol::families::iot_driver::{ChargingState, DeviceInformation, IotDriverDevice};
use ajazz_protocol::{
    DeviceDatabase, DeviceKind, KeyMatrix, KeyboardLayout, ProtocolError, SupportedDevice,
    detect_supported_devices, enumerate_hid_interfaces,
};

const WIRELESS_ONLY_NAME: &str = "AJAZZ";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMode {
    Cable,
    CableAndWireless,
    Wireless,
}

#[derive(Clone)]
pub struct KeyboardSnapshot {
    pub name: String,
    pub connection: ConnectionMode,
    pub wireless_link_ready: bool,
    pub control_path: Option<PathBuf>,
    pub information: Option<DeviceInformation>,
    pub battery_percent: Option<u8>,
    pub charging_state: Option<ChargingState>,
    pub lighting: Option<LightingSettings>,
    pub magnetism: Option<MagnetismProfile>,
    pub layout: Option<KeyboardLayout>,
    pub matrix: Option<KeyMatrix>,
}

impl KeyboardSnapshot {
    pub fn is_configurable(&self) -> bool {
        self.control_path.is_some()
    }
}

struct ReceiverReading {
    battery_percent: Option<u8>,
    link_ready: bool,
}

pub fn scan_devices() -> Result<Vec<KeyboardSnapshot>, ProtocolError> {
    let database = DeviceDatabase::builtin()?;
    let interfaces = enumerate_hid_interfaces()?;
    let supported_devices = detect_supported_devices(&database, &interfaces);

    let receiver_readings: Vec<ReceiverReading> = supported_devices
        .iter()
        .filter(|supported_device| supported_device.definition.kind == DeviceKind::Receiver)
        .map(read_receiver)
        .collect();
    let mut unclaimed_receivers = receiver_readings.into_iter();

    let mut keyboards: Vec<KeyboardSnapshot> = supported_devices
        .iter()
        .filter(|supported_device| supported_device.definition.kind == DeviceKind::Keyboard)
        .map(|supported_device| read_keyboard(supported_device, unclaimed_receivers.next()))
        .collect();

    keyboards.extend(unclaimed_receivers.map(|receiver| KeyboardSnapshot {
        name: WIRELESS_ONLY_NAME.to_owned(),
        connection: ConnectionMode::Wireless,
        wireless_link_ready: receiver.link_ready,
        control_path: None,
        information: None,
        battery_percent: receiver.battery_percent,
        charging_state: None,
        lighting: None,
        magnetism: None,
        layout: None,
        matrix: None,
    }));
    Ok(keyboards)
}

fn read_receiver(supported_device: &SupportedDevice) -> ReceiverReading {
    let status = IotDriverDevice::open(&supported_device.control_interface.hidraw_path)
        .and_then(|device| device.query_status())
        .ok();
    ReceiverReading {
        battery_percent: status.as_ref().and_then(|status| status.battery_percent),
        link_ready: status.is_some_and(|status| status.link_ready),
    }
}

fn read_keyboard(
    supported_device: &SupportedDevice,
    receiver: Option<ReceiverReading>,
) -> KeyboardSnapshot {
    let definition = &supported_device.definition;
    let control_path = supported_device.control_interface.hidraw_path.clone();
    let device = IotDriverDevice::open(&control_path).ok();
    let battery = device
        .as_ref()
        .and_then(|device| device.query_battery().ok());
    let receiver_battery = receiver
        .as_ref()
        .filter(|receiver| receiver.link_ready)
        .and_then(|receiver| receiver.battery_percent);
    KeyboardSnapshot {
        name: definition.name.clone(),
        connection: if receiver.is_some() {
            ConnectionMode::CableAndWireless
        } else {
            ConnectionMode::Cable
        },
        wireless_link_ready: receiver
            .as_ref()
            .is_some_and(|receiver| receiver.link_ready),
        information: device
            .as_ref()
            .and_then(|device| device.query_information().ok()),
        battery_percent: battery
            .and_then(|battery| battery.percent)
            .or(receiver_battery),
        charging_state: battery.map(|battery| battery.charging_state),
        lighting: device
            .as_ref()
            .and_then(|device| device.read_lighting().ok()),
        magnetism: device
            .as_ref()
            .and_then(|device| device.read_magnetism_profile().ok()),
        layout: definition
            .layout
            .as_deref()
            .and_then(|name| KeyboardLayout::builtin(name).ok()),
        matrix: definition
            .matrix
            .as_deref()
            .and_then(|name| KeyMatrix::builtin(name).ok()),
        control_path: Some(control_path),
    }
}

pub fn write_lighting(
    control_path: &PathBuf,
    settings: &LightingSettings,
) -> Result<LightingSettings, ProtocolError> {
    let device = IotDriverDevice::open(control_path)?;
    device.write_lighting(settings)?;
    device.wait_until_saved();
    device.read_lighting()
}

pub fn write_magnetism(
    control_path: &PathBuf,
    profile: &MagnetismProfile,
) -> Result<MagnetismProfile, ProtocolError> {
    let device = IotDriverDevice::open(control_path)?;
    device.write_magnetism_profile(profile)?;
    device.read_magnetism_profile()
}
