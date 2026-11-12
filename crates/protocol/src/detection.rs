use crate::device_database::{DeviceDatabase, DeviceDefinition};
use crate::discovery::HidInterface;
use crate::report_descriptor::TopLevelUsage;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportedDevice {
    pub definition: DeviceDefinition,
    pub control_interface: HidInterface,
}

pub fn detect_supported_devices(
    database: &DeviceDatabase,
    interfaces: &[HidInterface],
) -> Vec<SupportedDevice> {
    interfaces
        .iter()
        .filter_map(|interface| {
            let definition = database.find(interface.vendor_id, interface.product_id)?;
            let expected_usage = TopLevelUsage {
                usage_page: definition.control_usage_page,
                usage: definition.control_usage,
            };
            (interface.top_level_usage == Some(expected_usage)).then(|| SupportedDevice {
                definition: definition.clone(),
                control_interface: interface.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn receiver_interface(hidraw_name: &str, usage_page: u16, usage: u16) -> HidInterface {
        HidInterface {
            hidraw_path: PathBuf::from("/dev").join(hidraw_name),
            vendor_id: 0x3151,
            product_id: 0x502B,
            name: "2.4G Wireless Keyboard".to_owned(),
            interface_number: Some(2),
            top_level_usage: Some(TopLevelUsage { usage_page, usage }),
        }
    }

    #[test]
    fn selects_only_the_control_interface() {
        let database = DeviceDatabase::builtin().unwrap();
        let interfaces = vec![
            receiver_interface("hidraw5", 0x01, 0x06),
            receiver_interface("hidraw6", 0x0C, 0x01),
            receiver_interface("hidraw8", 0xFFFF, 0x02),
        ];
        let supported_devices = detect_supported_devices(&database, &interfaces);
        assert_eq!(supported_devices.len(), 1);
        assert_eq!(
            supported_devices[0].control_interface.hidraw_path,
            PathBuf::from("/dev/hidraw8")
        );
    }

    #[test]
    fn ignores_unknown_devices() {
        let database = DeviceDatabase::builtin().unwrap();
        let mut unknown_interface = receiver_interface("hidraw0", 0xFFFF, 0x02);
        unknown_interface.vendor_id = 0x046D;
        assert!(detect_supported_devices(&database, &[unknown_interface]).is_empty());
    }
}
