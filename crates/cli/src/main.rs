use std::process::ExitCode;

use ajazz_protocol::families::iot_driver::{IotDriverDevice, LightingSettings, RgbColor};
use ajazz_protocol::{
    DeviceDatabase, DeviceKind, ProtocolError, ProtocolFamily, SupportedDevice,
    detect_supported_devices, enumerate_hid_interfaces,
};
use clap::{Args, Parser, Subcommand};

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
    #[command(about = "Show battery and connection status of wireless receivers")]
    Status,
    #[command(about = "Show model identifier and firmware version of connected keyboards")]
    Info,
    #[command(about = "Show or change keyboard lighting")]
    Lighting {
        #[command(subcommand)]
        action: LightingAction,
    },
    #[command(about = "List every HID interface, useful when requesting support for a new device")]
    Interfaces,
}

#[derive(Subcommand)]
enum LightingAction {
    #[command(about = "Show current lighting settings")]
    Show,
    #[command(about = "Change lighting settings, keeping unspecified values unchanged")]
    Set(LightingArguments),
}

#[derive(Args)]
struct LightingArguments {
    #[arg(long, help = "Effect number")]
    effect: Option<u8>,
    #[arg(long, help = "Brightness level")]
    brightness: Option<u8>,
    #[arg(long, help = "Animation speed level")]
    speed: Option<u8>,
    #[arg(long, help = "Effect option byte")]
    option: Option<u8>,
    #[arg(long, value_parser = parse_color, help = "Color in hexadecimal, for example ff0000")]
    color: Option<RgbColor>,
}

fn parse_color(text: &str) -> Result<RgbColor, String> {
    let digits = text.trim_start_matches('#');
    if digits.len() != 6 {
        return Err("color must have six hexadecimal digits, for example ff0000".to_owned());
    }
    let component = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&digits[range], 16).map_err(|error| error.to_string())
    };
    Ok(RgbColor {
        red: component(0..2)?,
        green: component(2..4)?,
        blue: component(4..6)?,
    })
}

fn main() -> ExitCode {
    let command_line = CommandLine::parse();
    let result = match command_line.command {
        Command::List => list_devices(),
        Command::Status => show_status(),
        Command::Info => show_information(),
        Command::Lighting { action } => run_lighting_action(action),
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

fn find_keyboards() -> Result<Vec<SupportedDevice>, ProtocolError> {
    Ok(find_supported_devices()?
        .into_iter()
        .filter(|supported_device| {
            supported_device.definition.kind == DeviceKind::Keyboard
                && supported_device.definition.family == ProtocolFamily::IotDriver
        })
        .collect())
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
    let receivers: Vec<SupportedDevice> = find_supported_devices()?
        .into_iter()
        .filter(|supported_device| supported_device.definition.kind == DeviceKind::Receiver)
        .collect();
    if receivers.is_empty() {
        println!("No wireless receiver found.");
        return Ok(());
    }
    for receiver in receivers {
        let device = IotDriverDevice::open(&receiver.control_interface.hidraw_path)?;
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
            receiver.definition.name, battery_text, link_text
        );
    }
    Ok(())
}

fn show_information() -> Result<(), ProtocolError> {
    let keyboards = find_keyboards()?;
    if keyboards.is_empty() {
        println!("No supported keyboard connected by cable.");
        return Ok(());
    }
    for keyboard in keyboards {
        let device = IotDriverDevice::open(&keyboard.control_interface.hidraw_path)?;
        let information = device.query_information()?;
        println!(
            "{}: model {}, firmware {:#06x}",
            keyboard.definition.name, information.model_identifier, information.firmware_version
        );
    }
    Ok(())
}

fn run_lighting_action(action: LightingAction) -> Result<(), ProtocolError> {
    let keyboards = find_keyboards()?;
    if keyboards.is_empty() {
        println!("No supported keyboard connected by cable.");
        return Ok(());
    }
    for keyboard in keyboards {
        let device = IotDriverDevice::open(&keyboard.control_interface.hidraw_path)?;
        let current_settings = device.read_lighting()?;
        let displayed_settings = match &action {
            LightingAction::Show => current_settings,
            LightingAction::Set(arguments) => {
                let updated_settings = LightingSettings {
                    effect: arguments.effect.unwrap_or(current_settings.effect),
                    brightness: arguments.brightness.unwrap_or(current_settings.brightness),
                    speed: arguments.speed.unwrap_or(current_settings.speed),
                    option: arguments.option.unwrap_or(current_settings.option),
                    color: arguments.color.unwrap_or(current_settings.color),
                };
                device.write_lighting(&updated_settings)?;
                device.read_lighting()?
            }
        };
        println!(
            "{}: effect {}, brightness {}, speed {}, option {}, color {:02x}{:02x}{:02x}",
            keyboard.definition.name,
            displayed_settings.effect,
            displayed_settings.brightness,
            displayed_settings.speed,
            displayed_settings.option,
            displayed_settings.color.red,
            displayed_settings.color.green,
            displayed_settings.color.blue
        );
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
