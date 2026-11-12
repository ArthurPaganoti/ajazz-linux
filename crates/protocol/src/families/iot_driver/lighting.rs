use std::fmt;
use std::str::FromStr;

use crate::error::ProtocolError;

pub const SET_LIGHTING_OPCODE: u8 = 0x07;
pub const MAXIMUM_SPEED: u8 = 4;
pub const MAXIMUM_BRIGHTNESS: u8 = 4;
const RAINBOW_COLOR_MODE: u8 = 7;
const SINGLE_COLOR_MODE: u8 = 8;
const MUSIC_RAINBOW_COLOR_MODE: u8 = 0;
const MUSIC_SINGLE_COLOR_MODE: u8 = 4;
const LOW_NIBBLE_MASK: u8 = 0x0F;
const PURE_WHITE: RgbColor = RgbColor {
    red: 0xFF,
    green: 0xFF,
    blue: 0xFF,
};
const FIRMWARE_WHITE: RgbColor = RgbColor {
    red: 0xFA,
    green: 0xFF,
    blue: 0xFA,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl fmt::Display for RgbColor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:02x}{:02x}{:02x}",
            self.red, self.green, self.blue
        )
    }
}

impl FromStr for RgbColor {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.trim_start_matches('#');
        if digits.len() != 6
            || !digits
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        {
            return Err(format!(
                "invalid color `{text}`, expected six hexadecimal digits such as ff0000"
            ));
        }
        let component = |start: usize| u8::from_str_radix(&digits[start..start + 2], 16);
        Ok(Self {
            red: component(0).map_err(|error| error.to_string())?,
            green: component(2).map_err(|error| error.to_string())?,
            blue: component(4).map_err(|error| error.to_string())?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Rainbow,
    Single(RgbColor),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Right,
    Left,
    Down,
    Up,
    ZigZag,
    Return,
    Outward,
    Inward,
    AntiClockwise,
    Clockwise,
    Upright,
    Separate,
    Intersect,
}

impl Direction {
    pub const ALL: [Direction; 13] = [
        Self::Right,
        Self::Left,
        Self::Down,
        Self::Up,
        Self::ZigZag,
        Self::Return,
        Self::Outward,
        Self::Inward,
        Self::AntiClockwise,
        Self::Clockwise,
        Self::Upright,
        Self::Separate,
        Self::Intersect,
    ];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Down => "down",
            Self::Up => "up",
            Self::ZigZag => "zigzag",
            Self::Return => "return",
            Self::Outward => "outward",
            Self::Inward => "inward",
            Self::AntiClockwise => "anticlockwise",
            Self::Clockwise => "clockwise",
            Self::Upright => "upright",
            Self::Separate => "separate",
            Self::Intersect => "intersect",
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.identifier())
    }
}

impl FromStr for Direction {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|direction| direction.identifier() == text)
            .ok_or_else(|| format!("unknown direction `{text}`"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingEffect {
    Off,
    AlwaysOn,
    Breath,
    Neon,
    Wave,
    Ripple,
    Raindrop,
    Snake,
    PressAction,
    Converge,
    SineWave,
    Kaleidoscope,
    LineWave,
    UserPicture,
    Laser,
    CircleWave,
    Dazzling,
    RainDown,
    Meteor,
    PressActionOff,
    MusicFollowThree,
    ScreenColor,
    MusicFollowTwo,
    Train,
    Fireworks,
    UserColor,
}

impl LightingEffect {
    pub const ALL: [LightingEffect; 26] = [
        Self::Off,
        Self::AlwaysOn,
        Self::Breath,
        Self::Neon,
        Self::Wave,
        Self::Ripple,
        Self::Raindrop,
        Self::Snake,
        Self::PressAction,
        Self::Converge,
        Self::SineWave,
        Self::Kaleidoscope,
        Self::LineWave,
        Self::UserPicture,
        Self::Laser,
        Self::CircleWave,
        Self::Dazzling,
        Self::RainDown,
        Self::Meteor,
        Self::PressActionOff,
        Self::MusicFollowThree,
        Self::ScreenColor,
        Self::MusicFollowTwo,
        Self::Train,
        Self::Fireworks,
        Self::UserColor,
    ];

    pub fn code(self) -> u8 {
        Self::ALL
            .iter()
            .position(|effect| *effect == self)
            .map(|position| position as u8)
            .unwrap_or_default()
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::AlwaysOn => "always-on",
            Self::Breath => "breath",
            Self::Neon => "neon",
            Self::Wave => "wave",
            Self::Ripple => "ripple",
            Self::Raindrop => "raindrop",
            Self::Snake => "snake",
            Self::PressAction => "press-action",
            Self::Converge => "converge",
            Self::SineWave => "sine-wave",
            Self::Kaleidoscope => "kaleidoscope",
            Self::LineWave => "line-wave",
            Self::UserPicture => "user-picture",
            Self::Laser => "laser",
            Self::CircleWave => "circle-wave",
            Self::Dazzling => "dazzling",
            Self::RainDown => "rain-down",
            Self::Meteor => "meteor",
            Self::PressActionOff => "press-action-off",
            Self::MusicFollowThree => "music-follow-3",
            Self::ScreenColor => "screen-color",
            Self::MusicFollowTwo => "music-follow-2",
            Self::Train => "train",
            Self::Fireworks => "fireworks",
            Self::UserColor => "user-color",
        }
    }

    pub fn directions(self) -> &'static [Direction] {
        match self {
            Self::Wave => &[
                Direction::Right,
                Direction::Left,
                Direction::Down,
                Direction::Up,
            ],
            Self::Snake => &[Direction::ZigZag, Direction::Return],
            Self::Kaleidoscope => &[Direction::Outward, Direction::Inward],
            Self::LineWave | Self::Fireworks => &[Direction::Right, Direction::Left],
            Self::CircleWave => &[Direction::AntiClockwise, Direction::Clockwise],
            Self::MusicFollowThree | Self::MusicFollowTwo => &[
                Direction::Upright,
                Direction::Separate,
                Direction::Intersect,
            ],
            _ => &[],
        }
    }

    pub fn supports_speed(self) -> bool {
        !matches!(
            self,
            Self::Off
                | Self::AlwaysOn
                | Self::UserPicture
                | Self::MusicFollowThree
                | Self::ScreenColor
                | Self::MusicFollowTwo
                | Self::UserColor
        )
    }

    pub fn supports_color(self) -> bool {
        !matches!(
            self,
            Self::Off | Self::Neon | Self::UserPicture | Self::ScreenColor | Self::UserColor
        )
    }

    pub fn supports_brightness(self) -> bool {
        !matches!(
            self,
            Self::Off | Self::UserPicture | Self::ScreenColor | Self::UserColor
        )
    }

    fn uses_music_color_mode(self) -> bool {
        matches!(self, Self::MusicFollowThree | Self::MusicFollowTwo)
    }
}

impl fmt::Display for LightingEffect {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.identifier())
    }
}

impl FromStr for LightingEffect {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|effect| effect.identifier() == text)
            .ok_or_else(|| format!("unknown lighting effect `{text}`"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightingSettings {
    pub effect: LightingEffect,
    pub brightness: u8,
    pub speed: u8,
    pub direction: Option<Direction>,
    pub user_picture_slot: u8,
    pub color_mode: ColorMode,
}

impl LightingSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.brightness > MAXIMUM_BRIGHTNESS {
            return Err(format!(
                "brightness must be between 0 and {MAXIMUM_BRIGHTNESS}"
            ));
        }
        if self.speed > MAXIMUM_SPEED {
            return Err(format!("speed must be between 0 and {MAXIMUM_SPEED}"));
        }
        if let Some(direction) = self.direction
            && !self.effect.directions().contains(&direction)
        {
            return Err(format!(
                "effect `{}` does not support direction `{direction}`",
                self.effect
            ));
        }
        if self.effect == LightingEffect::UserPicture && !(1..=10).contains(&self.user_picture_slot)
        {
            return Err("user picture slot must be between 1 and 10".to_owned());
        }
        Ok(())
    }
}

pub fn encode_lighting(settings: &LightingSettings) -> [u8; 8] {
    let effect = settings.effect;
    let is_rainbow = settings.color_mode == ColorMode::Rainbow;
    let color_nibble = if effect.uses_music_color_mode() {
        if is_rainbow {
            MUSIC_RAINBOW_COLOR_MODE
        } else {
            MUSIC_SINGLE_COLOR_MODE
        }
    } else if is_rainbow {
        RAINBOW_COLOR_MODE
    } else {
        SINGLE_COLOR_MODE
    };
    let direction_index = settings
        .direction
        .and_then(|direction| {
            effect
                .directions()
                .iter()
                .position(|candidate| *candidate == direction)
        })
        .unwrap_or_default() as u8;
    let option = match effect {
        LightingEffect::Neon
        | LightingEffect::Off
        | LightingEffect::ScreenColor
        | LightingEffect::UserColor => RAINBOW_COLOR_MODE,
        LightingEffect::UserPicture => settings.user_picture_slot.saturating_sub(1) << 4,
        _ if effect.directions().is_empty() => color_nibble,
        _ => (direction_index << 4) | color_nibble,
    };
    let speed = if effect.supports_speed() {
        settings.speed.min(MAXIMUM_SPEED)
    } else {
        0
    };
    let brightness = match effect {
        LightingEffect::Off | LightingEffect::UserColor => 0,
        LightingEffect::UserPicture | LightingEffect::ScreenColor => MAXIMUM_BRIGHTNESS,
        _ => settings.brightness.min(MAXIMUM_BRIGHTNESS),
    };
    let color = match settings.color_mode {
        ColorMode::Single(color) if color == PURE_WHITE => FIRMWARE_WHITE,
        ColorMode::Single(color) => color,
        ColorMode::Rainbow => FIRMWARE_WHITE,
    };
    [
        SET_LIGHTING_OPCODE,
        effect.code(),
        MAXIMUM_SPEED - speed,
        brightness,
        option,
        color.red,
        color.green,
        color.blue,
    ]
}

pub fn decode_lighting(response_body: &[u8]) -> Result<LightingSettings, ProtocolError> {
    let fields = response_body.get(1..8).ok_or_else(|| {
        ProtocolError::UnexpectedResponse("lighting response is too short".to_owned())
    })?;
    let effect = LightingEffect::from_code(fields[0]).ok_or_else(|| {
        ProtocolError::UnexpectedResponse(format!("unknown lighting effect code {}", fields[0]))
    })?;
    let option = fields[3];
    let color_nibble = option & LOW_NIBBLE_MASK;
    let direction_index = usize::from(option >> 4);
    let is_rainbow = if effect.uses_music_color_mode() {
        color_nibble == MUSIC_RAINBOW_COLOR_MODE
    } else {
        color_nibble == RAINBOW_COLOR_MODE
    };
    let mut color = RgbColor {
        red: fields[4],
        green: fields[5],
        blue: fields[6],
    };
    if color == FIRMWARE_WHITE {
        color = PURE_WHITE;
    }
    Ok(LightingSettings {
        effect,
        brightness: fields[2],
        speed: MAXIMUM_SPEED.saturating_sub(fields[1]),
        direction: effect.directions().get(direction_index).copied(),
        user_picture_slot: (option >> 4) + 1,
        color_mode: if is_rainbow {
            ColorMode::Rainbow
        } else {
            ColorMode::Single(color)
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red() -> RgbColor {
        RgbColor {
            red: 0xFF,
            green: 0x00,
            blue: 0x00,
        }
    }

    #[test]
    fn effect_codes_follow_firmware_order() {
        assert_eq!(LightingEffect::Off.code(), 0);
        assert_eq!(LightingEffect::AlwaysOn.code(), 1);
        assert_eq!(LightingEffect::Wave.code(), 4);
        assert_eq!(LightingEffect::MusicFollowTwo.code(), 22);
        assert_eq!(LightingEffect::from_code(18), Some(LightingEffect::Meteor));
        assert_eq!(LightingEffect::from_code(99), None);
    }

    #[test]
    fn decodes_lighting_written_by_vendor_application() {
        let response = [0x87, 0x01, 0x04, 0x04, 0x07, 0xFF, 0x00, 0x00];
        let settings = decode_lighting(&response).unwrap();
        assert_eq!(settings.effect, LightingEffect::AlwaysOn);
        assert_eq!(settings.brightness, 4);
        assert_eq!(settings.speed, 0);
        assert_eq!(settings.color_mode, ColorMode::Rainbow);
    }

    #[test]
    fn encodes_single_color_always_on() {
        let settings = LightingSettings {
            effect: LightingEffect::AlwaysOn,
            brightness: 4,
            speed: 0,
            direction: None,
            user_picture_slot: 1,
            color_mode: ColorMode::Single(red()),
        };
        assert_eq!(
            encode_lighting(&settings),
            [0x07, 0x01, 0x04, 0x04, 0x08, 0xFF, 0x00, 0x00]
        );
    }

    #[test]
    fn encodes_wave_direction_and_inverted_speed() {
        let settings = LightingSettings {
            effect: LightingEffect::Wave,
            brightness: 2,
            speed: 3,
            direction: Some(Direction::Up),
            user_picture_slot: 1,
            color_mode: ColorMode::Single(red()),
        };
        let encoded = encode_lighting(&settings);
        assert_eq!(encoded[1], 4);
        assert_eq!(encoded[2], 1);
        assert_eq!(encoded[3], 2);
        assert_eq!(encoded[4], 0x38);
    }

    #[test]
    fn round_trips_every_effect_with_its_first_direction() {
        for effect in LightingEffect::ALL {
            let settings = LightingSettings {
                effect,
                brightness: 3,
                speed: 2,
                direction: effect.directions().first().copied(),
                user_picture_slot: 1,
                color_mode: ColorMode::Single(red()),
            };
            let encoded = encode_lighting(&settings);
            let decoded = decode_lighting(&encoded).unwrap();
            assert_eq!(decoded.effect, effect);
            assert_eq!(decoded.direction, settings.direction);
        }
    }

    #[test]
    fn substitutes_pure_white_like_vendor_application() {
        let settings = LightingSettings {
            effect: LightingEffect::AlwaysOn,
            brightness: 4,
            speed: 0,
            direction: None,
            user_picture_slot: 1,
            color_mode: ColorMode::Single(PURE_WHITE),
        };
        let encoded = encode_lighting(&settings);
        assert_eq!(&encoded[5..8], &[0xFA, 0xFF, 0xFA]);
        assert_eq!(
            decode_lighting(&encoded).unwrap().color_mode,
            ColorMode::Single(PURE_WHITE)
        );
    }

    #[test]
    fn rejects_unsupported_direction_and_out_of_range_values() {
        let mut settings = LightingSettings {
            effect: LightingEffect::Breath,
            brightness: 2,
            speed: 2,
            direction: Some(Direction::Left),
            user_picture_slot: 1,
            color_mode: ColorMode::Rainbow,
        };
        assert!(settings.validate().is_err());
        settings.direction = None;
        settings.brightness = 9;
        assert!(settings.validate().is_err());
    }

    #[test]
    fn parses_colors_and_identifiers() {
        assert_eq!("#ff0000".parse::<RgbColor>().unwrap(), red());
        assert!("ff00".parse::<RgbColor>().is_err());
        assert_eq!(
            "circle-wave".parse::<LightingEffect>().unwrap(),
            LightingEffect::CircleWave
        );
        assert_eq!(
            "anticlockwise".parse::<Direction>().unwrap(),
            Direction::AntiClockwise
        );
    }
}
