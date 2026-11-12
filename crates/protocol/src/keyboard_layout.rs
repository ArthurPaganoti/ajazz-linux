use serde::Deserialize;

use crate::error::ProtocolError;
use crate::key_matrix::KeyMatrix;
use crate::keycodes::key_name;

const AK680_MAX_LAYOUT: &str = include_str!("../data/layouts/ak680-max.toml");

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PhysicalKey {
    pub label: String,
    pub usage: u16,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    #[serde(default = "default_key_height")]
    pub height: f32,
    #[serde(default)]
    pub function_key: bool,
}

fn default_key_height() -> f32 {
    1.0
}

impl PhysicalKey {
    pub fn identifier(&self) -> Option<&'static str> {
        if self.function_key {
            return Some(crate::key_matrix::FUNCTION_KEY_NAME);
        }
        key_name(self.usage)
    }
}

#[derive(Debug, Deserialize)]
struct LayoutFile {
    #[serde(rename = "key")]
    keys: Vec<PhysicalKey>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyboardLayout {
    keys: Vec<PhysicalKey>,
}

impl KeyboardLayout {
    pub fn builtin(name: &str) -> Result<Self, ProtocolError> {
        let text = match name {
            "ak680-max" => AK680_MAX_LAYOUT,
            other => {
                return Err(ProtocolError::InvalidSetting(format!(
                    "unknown keyboard layout `{other}`"
                )));
            }
        };
        Self::parse(text)
    }

    pub fn parse(text: &str) -> Result<Self, ProtocolError> {
        let layout_file: LayoutFile = toml::from_str(text)?;
        Ok(Self {
            keys: layout_file.keys,
        })
    }

    pub fn keys(&self) -> &[PhysicalKey] {
        &self.keys
    }

    pub fn total_width(&self) -> f32 {
        self.keys
            .iter()
            .map(|key| key.x + key.width)
            .fold(0.0, f32::max)
    }

    pub fn total_height(&self) -> f32 {
        self.keys
            .iter()
            .map(|key| key.y + key.height)
            .fold(0.0, f32::max)
    }

    pub fn matrix_position(&self, key: &PhysicalKey, matrix: &KeyMatrix) -> Option<usize> {
        key.identifier()
            .and_then(|identifier| matrix.position_of(identifier))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_ak680_max_layout_as_standard_sixty_five_percent() {
        let layout = KeyboardLayout::builtin("ak680-max").unwrap();
        assert_eq!(layout.keys().len(), 68);
        assert_eq!(layout.total_width(), 16.0);
        assert_eq!(layout.total_height(), 5.0);
        let space = layout.keys().iter().find(|key| key.usage == 0x2C).unwrap();
        assert_eq!(space.width, 6.25);
    }

    #[test]
    fn every_physical_key_has_a_matrix_position() {
        let layout = KeyboardLayout::builtin("ak680-max").unwrap();
        let matrix = KeyMatrix::builtin("ak680-max").unwrap();
        for key in layout.keys() {
            assert!(
                layout.matrix_position(key, &matrix).is_some(),
                "key {} has no matrix position",
                key.label
            );
        }
        let key_a = layout.keys().iter().find(|key| key.label == "A").unwrap();
        assert_eq!(layout.matrix_position(key_a, &matrix), Some(9));
    }
}
