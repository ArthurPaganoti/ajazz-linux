use std::fmt;

use serde::Deserialize;

use crate::error::ProtocolError;

const BUILTIN_DEVICE_DATABASE: &str = include_str!("../data/devices.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceKind {
    Keyboard,
    Mouse,
    Receiver,
}

impl fmt::Display for DeviceKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Keyboard => "keyboard",
            Self::Mouse => "mouse",
            Self::Receiver => "receiver",
        };
        formatter.write_str(label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProtocolFamily {
    IotDriver,
}

impl fmt::Display for ProtocolFamily {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::IotDriver => "iot-driver",
        };
        formatter.write_str(label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceDefinition {
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub kind: DeviceKind,
    pub family: ProtocolFamily,
    pub control_usage_page: u16,
    pub control_usage: u16,
    #[serde(default)]
    pub matrix: Option<String>,
    #[serde(default)]
    pub layout: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DeviceDatabaseFile {
    #[serde(rename = "device", default)]
    devices: Vec<DeviceDefinition>,
}

#[derive(Debug, Clone)]
pub struct DeviceDatabase {
    definitions: Vec<DeviceDefinition>,
}

impl DeviceDatabase {
    pub fn builtin() -> Result<Self, ProtocolError> {
        Self::from_toml(BUILTIN_DEVICE_DATABASE)
    }

    pub fn from_toml(text: &str) -> Result<Self, ProtocolError> {
        let database_file: DeviceDatabaseFile = toml::from_str(text)?;
        Ok(Self {
            definitions: database_file.devices,
        })
    }

    pub fn definitions(&self) -> &[DeviceDefinition] {
        &self.definitions
    }

    pub fn find(&self, vendor_id: u16, product_id: u16) -> Option<&DeviceDefinition> {
        self.definitions.iter().find(|definition| {
            definition.vendor_id == vendor_id && definition.product_id == product_id
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_database_is_valid_and_contains_receiver() {
        let database = DeviceDatabase::builtin().unwrap();
        let receiver = database.find(0x3151, 0x502B).unwrap();
        assert_eq!(receiver.kind, DeviceKind::Receiver);
        assert_eq!(receiver.family, ProtocolFamily::IotDriver);
        assert_eq!(receiver.control_usage_page, 0xFFFF);
        assert_eq!(receiver.control_usage, 0x02);
    }

    #[test]
    fn builtin_database_has_no_duplicate_identifiers() {
        let database = DeviceDatabase::builtin().unwrap();
        let definitions = database.definitions();
        for (index, definition) in definitions.iter().enumerate() {
            let duplicate = definitions[index + 1..].iter().any(|other| {
                other.vendor_id == definition.vendor_id && other.product_id == definition.product_id
            });
            assert!(!duplicate, "duplicate entry for {}", definition.name);
        }
    }

    #[test]
    fn rejects_unknown_protocol_family() {
        let text = "[[device]]\nname = \"Test\"\nvendor_id = 1\nproduct_id = 2\nkind = \"mouse\"\nfamily = \"unknown\"\ncontrol_usage_page = 0xffff\ncontrol_usage = 2\n";
        assert!(DeviceDatabase::from_toml(text).is_err());
    }
}
