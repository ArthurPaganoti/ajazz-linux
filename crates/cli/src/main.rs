use std::process::ExitCode;

use ajazz_protocol::families::iot_driver::lighting::{
    ColorMode, Direction, LightingEffect, LightingSettings, RgbColor,
};
use ajazz_protocol::families::iot_driver::magnetism::{
    KeyMode, KeyModeSetting, MagnetismProfile, Millimeters, TravelParameter, format_millimeters,
};
use ajazz_protocol::families::iot_driver::{ChargingState, IotDriverDevice};
use ajazz_protocol::{
    DeviceDatabase, DeviceKind, KeyMatrix, ProtocolError, ProtocolFamily, SupportedDevice,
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
    #[command(about = "Show or change magnetic switch settings per key")]
    Magnetism {
        #[command(subcommand)]
        action: MagnetismAction,
    },
    #[command(about = "List every HID interface, useful when requesting support for a new device")]
    Interfaces,
}

#[derive(Subcommand)]
enum MagnetismAction {
    #[command(about = "Show actuation, release, rapid trigger and dead zone of each key")]
    Show(KeySelection),
    #[command(about = "Change magnetic switch settings of the selected keys")]
    Set(MagnetismArguments),
}

#[derive(Args)]
struct KeySelection {
    #[arg(
        long,
        value_delimiter = ',',
        help = "Comma separated key names, for example a,w,s,d. All keys when omitted"
    )]
    keys: Vec<String>,
}

#[derive(Args)]
struct MagnetismArguments {
    #[command(flatten)]
    selection: KeySelection,
    #[arg(long, help = "Actuation point in millimeters, from 0.10 to 3.40")]
    actuation: Option<Millimeters>,
    #[arg(long, help = "Release point in millimeters, from 0.10 to 3.40")]
    release: Option<Millimeters>,
    #[arg(long, help = "Enable or disable rapid trigger")]
    rapid_trigger: Option<Toggle>,
    #[arg(
        long,
        help = "Rapid trigger press sensitivity in millimeters, from 0.01 to 2.00"
    )]
    rapid_trigger_press: Option<Millimeters>,
    #[arg(
        long,
        help = "Rapid trigger release sensitivity in millimeters, from 0.01 to 2.00"
    )]
    rapid_trigger_release: Option<Millimeters>,
    #[arg(long, help = "Dead zone in millimeters, from 0.00 to 1.00")]
    dead_zone: Option<Millimeters>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Toggle {
    On,
    Off,
}

#[derive(Subcommand)]
enum LightingAction {
    #[command(about = "Show current lighting settings")]
    Show,
    #[command(about = "List available lighting effects and their directions")]
    Effects,
    #[command(about = "Change lighting settings, keeping unspecified values unchanged")]
    Set(LightingArguments),
}

#[derive(Args)]
struct LightingArguments {
    #[arg(long, help = "Effect name, see `ajazz-linux lighting effects`")]
    effect: Option<LightingEffect>,
    #[arg(long, help = "Brightness from 0 to 4")]
    brightness: Option<u8>,
    #[arg(long, help = "Animation speed from 0 to 4")]
    speed: Option<u8>,
    #[arg(long, help = "Animation direction, see `ajazz-linux lighting effects`")]
    direction: Option<Direction>,
    #[arg(long, help = "Single color in hexadecimal, for example ff0000")]
    color: Option<RgbColor>,
    #[arg(
        long,
        conflicts_with = "color",
        help = "Use rainbow colors instead of a single color"
    )]
    rainbow: bool,
    #[arg(
        long,
        help = "Custom picture slot from 1 to 10, used by the user-picture effect"
    )]
    picture_slot: Option<u8>,
}

fn main() -> ExitCode {
    let command_line = CommandLine::parse();
    let result = match command_line.command {
        Command::List => list_devices(),
        Command::Status => show_status(),
        Command::Info => show_information(),
        Command::Lighting { action } => run_lighting_action(action),
        Command::Magnetism { action } => run_magnetism_action(action),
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
    let supported_devices = find_supported_devices()?;
    if supported_devices.is_empty() {
        println!("No supported device found.");
        return Ok(());
    }
    for supported_device in supported_devices {
        let definition = &supported_device.definition;
        let device = IotDriverDevice::open(&supported_device.control_interface.hidraw_path)?;
        match definition.kind {
            DeviceKind::Receiver => {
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
            DeviceKind::Keyboard | DeviceKind::Mouse => {
                let battery = device.query_battery()?;
                let charging_text = match battery.charging_state {
                    ChargingState::Charging => "charging",
                    ChargingState::Full => "fully charged",
                    ChargingState::Discharging => "not charging",
                };
                let battery_text = battery
                    .percent
                    .map(|percent| format!("{percent}%"))
                    .unwrap_or_else(|| "unknown".to_owned());
                println!(
                    "{}: battery {}, {}",
                    definition.name, battery_text, charging_text
                );
            }
        }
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

fn list_lighting_effects() {
    for effect in LightingEffect::ALL {
        let directions = effect
            .directions()
            .iter()
            .map(|direction| direction.identifier())
            .collect::<Vec<_>>()
            .join(", ");
        let mut capabilities = Vec::new();
        if effect.supports_brightness() {
            capabilities.push("brightness");
        }
        if effect.supports_speed() {
            capabilities.push("speed");
        }
        if effect.supports_color() {
            capabilities.push("color");
        }
        let directions_text = if directions.is_empty() {
            String::new()
        } else {
            format!("  directions: {directions}")
        };
        println!(
            "{:<18} {}{}",
            effect.identifier(),
            capabilities.join(", "),
            directions_text
        );
    }
}

fn describe_lighting(settings: &LightingSettings) -> String {
    let color_text = match settings.color_mode {
        ColorMode::Rainbow => "rainbow".to_owned(),
        ColorMode::Single(color) => format!("color {color}"),
    };
    let direction_text = settings
        .direction
        .map(|direction| format!(", direction {direction}"))
        .unwrap_or_default();
    format!(
        "effect {}, brightness {}, speed {}{}, {}",
        settings.effect, settings.brightness, settings.speed, direction_text, color_text
    )
}

fn run_lighting_action(action: LightingAction) -> Result<(), ProtocolError> {
    if matches!(action, LightingAction::Effects) {
        list_lighting_effects();
        return Ok(());
    }
    let keyboards = find_keyboards()?;
    if keyboards.is_empty() {
        println!("No supported keyboard connected by cable.");
        return Ok(());
    }
    for keyboard in keyboards {
        let device = IotDriverDevice::open(&keyboard.control_interface.hidraw_path)?;
        let current_settings = device.read_lighting()?;
        let displayed_settings = match &action {
            LightingAction::Set(arguments) => {
                let effect = arguments.effect.unwrap_or(current_settings.effect);
                let direction = arguments.direction.or_else(|| {
                    current_settings
                        .direction
                        .filter(|direction| effect.directions().contains(direction))
                        .or_else(|| effect.directions().first().copied())
                });
                let color_mode = if arguments.rainbow {
                    ColorMode::Rainbow
                } else {
                    arguments
                        .color
                        .map(ColorMode::Single)
                        .unwrap_or(current_settings.color_mode)
                };
                let updated_settings = LightingSettings {
                    effect,
                    brightness: arguments.brightness.unwrap_or(current_settings.brightness),
                    speed: arguments.speed.unwrap_or(current_settings.speed),
                    direction,
                    user_picture_slot: arguments
                        .picture_slot
                        .unwrap_or(current_settings.user_picture_slot),
                    color_mode,
                };
                device.write_lighting(&updated_settings)?;
                device.read_lighting()?
            }
            LightingAction::Show | LightingAction::Effects => current_settings,
        };
        println!(
            "{}: {}",
            keyboard.definition.name,
            describe_lighting(&displayed_settings)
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

fn load_matrix(keyboard: &SupportedDevice) -> Result<KeyMatrix, ProtocolError> {
    let matrix_name = keyboard.definition.matrix.as_deref().ok_or_else(|| {
        ProtocolError::InvalidSetting(format!(
            "{} has no key matrix in the device database yet",
            keyboard.definition.name
        ))
    })?;
    KeyMatrix::builtin(matrix_name)
}

fn select_positions(
    matrix: &KeyMatrix,
    selection: &KeySelection,
) -> Result<Vec<(usize, String)>, ProtocolError> {
    if selection.keys.is_empty() {
        return Ok(matrix
            .keys()
            .map(|(position, name)| (position, name.to_owned()))
            .collect());
    }
    selection
        .keys
        .iter()
        .map(|key_name| {
            matrix
                .position_of(key_name)
                .map(|position| (position, key_name.trim().to_ascii_lowercase()))
                .ok_or_else(|| {
                    ProtocolError::InvalidSetting(format!(
                        "key `{key_name}` does not exist on this keyboard"
                    ))
                })
        })
        .collect()
}

fn print_magnetism_table(profile: &MagnetismProfile, positions: &[(usize, String)]) {
    println!(
        "{:<14} {:>9} {:>8} {:>13} {:>8} {:>10} {:>9}  mode",
        "key", "actuation", "release", "rapid-trigger", "rt-press", "rt-release", "dead-zone"
    );
    for (position, name) in positions {
        let key_mode = profile.key_mode(*position).unwrap_or(KeyModeSetting {
            mode: KeyMode::Normal,
            rapid_trigger: false,
        });
        let value = |parameter: TravelParameter| {
            profile
                .travel_values(parameter)
                .get(*position)
                .map(|value| format_millimeters(*value))
                .unwrap_or_else(|| "-".to_owned())
        };
        println!(
            "{:<14} {:>9} {:>8} {:>13} {:>8} {:>10} {:>9}  {}",
            name,
            value(TravelParameter::Actuation),
            value(TravelParameter::Release),
            if key_mode.rapid_trigger { "on" } else { "off" },
            value(TravelParameter::RapidTriggerPress),
            value(TravelParameter::RapidTriggerRelease),
            value(TravelParameter::DeadZone),
            key_mode.mode
        );
    }
}

fn run_magnetism_action(action: MagnetismAction) -> Result<(), ProtocolError> {
    let keyboards = find_keyboards()?;
    if keyboards.is_empty() {
        println!("No supported keyboard connected by cable.");
        return Ok(());
    }
    for keyboard in keyboards {
        let matrix = load_matrix(&keyboard)?;
        let device = IotDriverDevice::open(&keyboard.control_interface.hidraw_path)?;
        let mut profile = device.read_magnetism_profile()?;
        println!("{}", keyboard.definition.name);
        match &action {
            MagnetismAction::Show(selection) => {
                let positions = select_positions(&matrix, selection)?;
                print_magnetism_table(&profile, &positions);
            }
            MagnetismAction::Set(arguments) => {
                let positions = select_positions(&matrix, &arguments.selection)?;
                let travel_changes = [
                    (TravelParameter::Actuation, arguments.actuation),
                    (TravelParameter::Release, arguments.release),
                    (
                        TravelParameter::RapidTriggerPress,
                        arguments.rapid_trigger_press,
                    ),
                    (
                        TravelParameter::RapidTriggerRelease,
                        arguments.rapid_trigger_release,
                    ),
                    (TravelParameter::DeadZone, arguments.dead_zone),
                ];
                for (parameter, change) in travel_changes {
                    if let Some(Millimeters(hundredths)) = change {
                        parameter.validate(hundredths)?;
                        let values = profile.travel_values_mut(parameter);
                        for (position, _) in &positions {
                            values[*position] = hundredths;
                        }
                    }
                }
                if let Some(toggle) = arguments.rapid_trigger {
                    for (position, _) in &positions {
                        let mut setting = KeyModeSetting::from_byte(profile.key_modes[*position]);
                        setting.rapid_trigger = matches!(toggle, Toggle::On);
                        profile.key_modes[*position] = setting.to_byte();
                    }
                }
                device.write_magnetism_profile(&profile)?;
                let updated_profile = device.read_magnetism_profile()?;
                print_magnetism_table(&updated_profile, &positions);
            }
        }
    }
    Ok(())
}
