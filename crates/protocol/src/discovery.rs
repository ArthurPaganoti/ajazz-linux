use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::ProtocolError;
use crate::report_descriptor::{TopLevelUsage, parse_top_level_usage};

const SYSFS_HIDRAW_ROOT: &str = "/sys/class/hidraw";
const DEVICE_ROOT: &str = "/dev";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidInterface {
    pub hidraw_path: PathBuf,
    pub vendor_id: u16,
    pub product_id: u16,
    pub name: String,
    pub interface_number: Option<u8>,
    pub top_level_usage: Option<TopLevelUsage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UeventIdentity {
    pub vendor_id: u16,
    pub product_id: u16,
    pub name: String,
}

pub fn enumerate_hid_interfaces() -> Result<Vec<HidInterface>, ProtocolError> {
    enumerate_hid_interfaces_from(Path::new(SYSFS_HIDRAW_ROOT), Path::new(DEVICE_ROOT))
}

pub fn enumerate_hid_interfaces_from(
    sysfs_root: &Path,
    device_root: &Path,
) -> Result<Vec<HidInterface>, ProtocolError> {
    let entries = match fs::read_dir(sysfs_root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(ProtocolError::io(sysfs_root, error)),
    };

    let mut interfaces: Vec<HidInterface> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| read_hid_interface(&entry.path(), device_root))
        .collect();
    interfaces.sort_by(|first, second| first.hidraw_path.cmp(&second.hidraw_path));
    Ok(interfaces)
}

fn read_hid_interface(sysfs_entry: &Path, device_root: &Path) -> Option<HidInterface> {
    let hidraw_name = sysfs_entry.file_name()?.to_str()?.to_owned();
    let device_directory = sysfs_entry.join("device");
    let uevent_text = fs::read_to_string(device_directory.join("uevent")).ok()?;
    let identity = parse_uevent(&uevent_text)?;
    let top_level_usage = fs::read(device_directory.join("report_descriptor"))
        .ok()
        .and_then(|descriptor| parse_top_level_usage(&descriptor));
    let interface_number = fs::canonicalize(&device_directory)
        .ok()
        .and_then(|resolved_path| {
            let interface_directory = resolved_path.parent()?.file_name()?.to_str()?.to_owned();
            parse_interface_number(&interface_directory)
        });

    Some(HidInterface {
        hidraw_path: device_root.join(hidraw_name),
        vendor_id: identity.vendor_id,
        product_id: identity.product_id,
        name: identity.name,
        interface_number,
        top_level_usage,
    })
}

pub fn parse_uevent(text: &str) -> Option<UeventIdentity> {
    let mut vendor_and_product = None;
    let mut name = String::new();

    for line in text.lines() {
        if let Some(hid_identifier) = line.strip_prefix("HID_ID=") {
            let mut fields = hid_identifier.split(':').skip(1);
            let vendor_id = u32::from_str_radix(fields.next()?, 16).ok()? as u16;
            let product_id = u32::from_str_radix(fields.next()?, 16).ok()? as u16;
            vendor_and_product = Some((vendor_id, product_id));
        } else if let Some(hid_name) = line.strip_prefix("HID_NAME=") {
            name = hid_name.trim().to_owned();
        }
    }

    let (vendor_id, product_id) = vendor_and_product?;
    Some(UeventIdentity {
        vendor_id,
        product_id,
        name,
    })
}

pub fn parse_interface_number(interface_directory: &str) -> Option<u8> {
    let (_, interface_number) = interface_directory.rsplit_once('.')?;
    interface_number.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hid_identity_from_uevent() {
        let uevent_text = "DRIVER=hid-generic\nHID_ID=0003:00003151:0000502B\nHID_NAME=       2.4G Wireless Keyboard\nHID_PHYS=usb-0000:00:14.0-1/input2\n";
        assert_eq!(
            parse_uevent(uevent_text),
            Some(UeventIdentity {
                vendor_id: 0x3151,
                product_id: 0x502B,
                name: "2.4G Wireless Keyboard".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_uevent_without_hid_identifier() {
        assert_eq!(parse_uevent("HID_NAME=Keyboard\n"), None);
    }

    #[test]
    fn parses_interface_number_from_usb_interface_directory() {
        assert_eq!(parse_interface_number("1-1:1.2"), Some(2));
        assert_eq!(parse_interface_number("1-13.1.2:1.0"), Some(0));
        assert_eq!(parse_interface_number("usb1"), None);
    }

    #[test]
    fn missing_sysfs_root_yields_no_interfaces() {
        let interfaces = enumerate_hid_interfaces_from(
            Path::new("/nonexistent/ajazz-linux/hidraw"),
            Path::new("/dev"),
        )
        .unwrap();
        assert!(interfaces.is_empty());
    }
}
