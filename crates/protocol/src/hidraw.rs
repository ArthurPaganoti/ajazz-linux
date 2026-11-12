use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

use crate::error::ProtocolError;

const IOCTL_DIRECTION_READ_WRITE: u64 = 3;
const IOCTL_TYPE_HID: u64 = b'H' as u64;
const SET_FEATURE_NUMBER: u64 = 0x06;
const GET_FEATURE_NUMBER: u64 = 0x07;
const MAXIMUM_REPORT_LENGTH: usize = 4096;

fn request_code(number: u64, length: usize) -> libc::Ioctl {
    ((IOCTL_DIRECTION_READ_WRITE << 30) | ((length as u64) << 16) | (IOCTL_TYPE_HID << 8) | number)
        as libc::Ioctl
}

pub struct HidrawDevice {
    path: PathBuf,
    file: File,
}

impl HidrawDevice {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ProtocolError> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .map_err(|source| ProtocolError::io(&path, source))?;
        Ok(Self { path, file })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn send_feature_report(&self, report: &[u8]) -> Result<(), ProtocolError> {
        ensure_report_length(report.len())?;
        let mut report_buffer = report.to_vec();
        self.execute_request(SET_FEATURE_NUMBER, &mut report_buffer)?;
        Ok(())
    }

    pub fn get_feature_report(
        &self,
        report_id: u8,
        length: usize,
    ) -> Result<Vec<u8>, ProtocolError> {
        ensure_report_length(length)?;
        let mut report_buffer = vec![0u8; length];
        if let Some(first_byte) = report_buffer.first_mut() {
            *first_byte = report_id;
        }
        let received_length = self.execute_request(GET_FEATURE_NUMBER, &mut report_buffer)?;
        report_buffer.truncate(received_length);
        Ok(report_buffer)
    }

    fn execute_request(
        &self,
        number: u64,
        report_buffer: &mut [u8],
    ) -> Result<usize, ProtocolError> {
        let file_descriptor = self.file.as_raw_fd();
        let request = request_code(number, report_buffer.len());
        let result = unsafe { libc::ioctl(file_descriptor, request, report_buffer.as_mut_ptr()) };
        if result < 0 {
            return Err(ProtocolError::io(
                &self.path,
                std::io::Error::last_os_error(),
            ));
        }
        Ok(result as usize)
    }
}

fn ensure_report_length(length: usize) -> Result<(), ProtocolError> {
    if length == 0 || length > MAXIMUM_REPORT_LENGTH {
        return Err(ProtocolError::ReportTooLarge {
            length,
            maximum: MAXIMUM_REPORT_LENGTH,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_codes_match_linux_hidraw_definitions() {
        assert_eq!(request_code(SET_FEATURE_NUMBER, 65) as u64, 0xC041_4806);
        assert_eq!(request_code(GET_FEATURE_NUMBER, 65) as u64, 0xC041_4807);
    }

    #[test]
    fn rejects_empty_and_oversized_reports() {
        assert!(ensure_report_length(0).is_err());
        assert!(ensure_report_length(MAXIMUM_REPORT_LENGTH + 1).is_err());
        assert!(ensure_report_length(65).is_ok());
    }
}
