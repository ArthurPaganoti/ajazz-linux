use crate::error::ProtocolError;
use crate::keycodes::{key_name, key_usage};

const AK680_MAX_MATRIX: &str = include_str!("../data/matrices/ak680-max.txt");
const FUNCTION_KEY_ENTRY: [u8; 4] = [0x0A, 0x01, 0x00, 0x00];
pub const FUNCTION_KEY_NAME: &str = "fn";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixEntry {
    pub bytes: [u8; 4],
}

impl MatrixEntry {
    pub fn usage(&self) -> Option<u16> {
        (self.bytes[0] == 0 && self.bytes[2] != 0).then_some(u16::from(self.bytes[2]))
    }

    pub fn is_function_key(&self) -> bool {
        self.bytes == FUNCTION_KEY_ENTRY
    }

    pub fn name(&self) -> Option<&'static str> {
        if self.is_function_key() {
            return Some(FUNCTION_KEY_NAME);
        }
        self.usage().and_then(key_name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMatrix {
    entries: Vec<MatrixEntry>,
}

impl KeyMatrix {
    pub fn builtin(name: &str) -> Result<Self, ProtocolError> {
        let text = match name {
            "ak680-max" => AK680_MAX_MATRIX,
            other => {
                return Err(ProtocolError::InvalidSetting(format!(
                    "unknown key matrix `{other}`"
                )));
            }
        };
        Self::parse(text)
    }

    pub fn parse(text: &str) -> Result<Self, ProtocolError> {
        let entries = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let bytes: Vec<u8> = line
                    .split_whitespace()
                    .map(|value| u8::from_str_radix(value, 16))
                    .collect::<Result<_, _>>()
                    .map_err(|error| {
                        ProtocolError::InvalidSetting(format!(
                            "invalid matrix line `{line}`: {error}"
                        ))
                    })?;
                let bytes: [u8; 4] = bytes.try_into().map_err(|_| {
                    ProtocolError::InvalidSetting(format!("matrix line `{line}` must have 4 bytes"))
                })?;
                Ok(MatrixEntry { bytes })
            })
            .collect::<Result<Vec<_>, ProtocolError>>()?;
        Ok(Self { entries })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entry(&self, position: usize) -> Option<MatrixEntry> {
        self.entries.get(position).copied()
    }

    pub fn keys(&self) -> impl Iterator<Item = (usize, &'static str)> + '_ {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(position, entry)| entry.name().map(|name| (position, name)))
    }

    pub fn position_of(&self, name: &str) -> Option<usize> {
        let normalized_name = name.trim().to_ascii_lowercase();
        if normalized_name == FUNCTION_KEY_NAME {
            return self.entries.iter().position(MatrixEntry::is_function_key);
        }
        let usage = key_usage(&normalized_name)?;
        self.entries
            .iter()
            .position(|entry| entry.usage() == Some(usage))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_ak680_max_matrix() {
        let matrix = KeyMatrix::builtin("ak680-max").unwrap();
        assert_eq!(matrix.len(), 128);
        assert_eq!(matrix.keys().count(), 68);
        assert_eq!(matrix.position_of("a"), Some(9));
        assert_eq!(matrix.position_of("escape"), Some(1));
        assert_eq!(matrix.position_of("fn"), Some(65));
        assert_eq!(matrix.entry(9).unwrap().name(), Some("a"));
    }

    #[test]
    fn rejects_unknown_matrix_and_malformed_lines() {
        assert!(KeyMatrix::builtin("missing").is_err());
        assert!(KeyMatrix::parse("00 00 zz 00").is_err());
        assert!(KeyMatrix::parse("00 00 04").is_err());
    }
}
