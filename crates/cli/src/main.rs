use std::process::ExitCode;

use ajazz_protocol::families::iot_driver::IotDriverDevice;
use ajazz_protocol::{
    DeviceDatabase, ProtocolError, ProtocolFamily, SupportedDevice, detect_supported_devices,
    enumerate_hid_interfaces,
};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ajazz-linux",
    version,
    about = "Unofficial configurator for AJAZZ peripherals"
)]
struct CommandLine {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "List connected supported devices")]
    List,
    #[command(about = "Show battery and connection status of connected devices")]
    Status,
    #[command(about = "List every HID interface, useful when requesting support for a new device")]
    Interfaces,
}

fn main() -> ExitCode {
    let command_line = CommandLine::parse();
    let result = match command_line.command {
        Command::List => list_devices(),
        Command::Status => show_status(),
        Command::Interfaces => list_interfaces(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn find_supported_devices() -> Result<Vec<SupportedDevice>, ProtocolError> {
    let database = DeviceDatabase::builtin()?;
    let interfaces = enumerate_hid_interfaces()?;
    Ok(detect_supported_devices(&database, &interfaces))
}

fn list_devices() -> Result<(), ProtocolError> {
    let supported_devices = find_supported_devices()?;
    if supported_devices.is_empty() {
        println!(
            "No supported device found. Run `ajazz-linux interfaces` to inspect connected devices."
        );
        return Ok(());
    }
    for supported_device in supported_devices {
        let definition = &supported_device.definition;
        println!(
            "{:04x}:{:04x}  {:<9} {:<11} {}  ({})",
            definition.vendor_id,
            definition.product_id,
            definition.kind,
            definition.family,
            definition.name,
            supported_device.control_interface.hidraw_path.display()
        );
    }
    Ok(())
}

fn show_status() -> Result<(), ProtocolError> {
    let supported_devices = find_supported_devices()?;
    if supported_devices.is_empty() {
        println!("No supported device found.");
        return Ok(());
    }
    for supported_device in supported_devices {
        let definition = &supported_device.definition;
        match definition.family {
            ProtocolFamily::IotDriver => {
                let device =
                    IotDriverDevice::open(&supported_device.control_interface.hidraw_path)?;
                let status = device.query_status()?;
                let battery_text = status
                    .battery_percent
                    .map(|percent| format!("{percent}%"))
                    .unwrap_or_else(|| "unknown".to_owned());
                let link_text = if status.link_ready {
                    "connected"
                } else {
                    "not ready"
                };
                println!(
                    "{}: battery {}, link {}",
                    definition.name, battery_text, link_text
                );
            }
        }
    }
    Ok(())
}

fn list_interfaces() -> Result<(), ProtocolError> {
    for interface in enumerate_hid_interfaces()? {
        let interface_text = interface
            .interface_number
            .map(|number| number.to_string())
            .unwrap_or_else(|| "-".to_owned());
        let usage_text = interface
            .top_level_usage
            .map(|usage| format!("{:04x}:{:04x}", usage.usage_page, usage.usage))
            .unwrap_or_else(|| "-".to_owned());
        println!(
            "{:<14} {:04x}:{:04x}  interface {:<2} usage {}  {}",
            interface.hidraw_path.display(),
            interface.vendor_id,
            interface.product_id,
            interface_text,
            usage_text,
            interface.name
        );
    }
    Ok(())
}
