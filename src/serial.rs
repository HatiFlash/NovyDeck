//! Port série USB minimal, pour les decks qui n'exposent pas d'interface HID.
use anyhow::{ensure, Context, Result};
use std::cell::Cell;
use windows_sys::Win32::{
    Devices::Communication::*,
    Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{CreateFileW, ReadFile, WriteFile, OPEN_EXISTING},
    System::Registry::*,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
struct Key(HKEY);
impl Key {
    fn open(parent: HKEY, path: &str) -> Option<Self> {
        let mut key = std::ptr::null_mut();
        let status = unsafe { RegOpenKeyExW(parent, wide(path).as_ptr(), 0, KEY_READ, &mut key) };
        (status == 0).then_some(Self(key))
    }
    fn children(&self) -> Vec<String> {
        (0..)
            .map_while(|index| {
                let mut name = [0u16; 256];
                let mut length = name.len() as u32;
                let status = unsafe {
                    RegEnumKeyExW(
                        self.0,
                        index,
                        name.as_mut_ptr(),
                        &mut length,
                        std::ptr::null(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
                (status == 0).then(|| String::from_utf16_lossy(&name[..length as usize]))
            })
            .collect()
    }
    /// Valeurs texte de la clé ; les autres types sont ignorés.
    fn texts(&self) -> Vec<(String, String)> {
        let mut found = Vec::new();
        for index in 0.. {
            let (mut name, mut data) = ([0u16; 256], [0u16; 128]);
            let (mut name_len, mut bytes, mut kind) =
                (name.len() as u32, (data.len() * 2) as u32, 0);
            let status = unsafe {
                RegEnumValueW(
                    self.0,
                    index,
                    name.as_mut_ptr(),
                    &mut name_len,
                    std::ptr::null(),
                    &mut kind,
                    data.as_mut_ptr().cast(),
                    &mut bytes,
                )
            };
            // 234 : valeur trop longue pour ce tampon, donc jamais un nom de port.
            if status == 234 {
                continue;
            }
            if status != 0 {
                break;
            }
            if kind == REG_SZ {
                let data = &data[..bytes as usize / 2];
                found.push((
                    String::from_utf16_lossy(&name[..name_len as usize]),
                    String::from_utf16_lossy(data)
                        .trim_end_matches('\0')
                        .to_owned(),
                ));
            }
        }
        found
    }
}
impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

/// Port COM actuellement branché d'un périphérique USB (ex. « COM5 »).
pub fn find_port(vid: u16, pid: u16) -> Option<String> {
    let active: Vec<String> = Key::open(HKEY_LOCAL_MACHINE, r"HARDWARE\DEVICEMAP\SERIALCOMM")?
        .texts()
        .into_iter()
        .map(|(_, port)| port)
        .collect();
    if active.is_empty() {
        return None;
    }
    let usb = Key::open(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Enum\USB")?;
    let prefix = format!("VID_{vid:04X}&PID_{pid:04X}");
    for device in usb.children() {
        if !device.to_ascii_uppercase().starts_with(&prefix) {
            continue;
        }
        let Some(device) = Key::open(usb.0, &device) else {
            continue;
        };
        for instance in device.children() {
            let port = Key::open(device.0, &format!(r"{instance}\Device Parameters"))
                .map(|key| key.texts())
                .unwrap_or_default()
                .into_iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("PortName"));
            if let Some((_, port)) = port.filter(|(_, port)| active.contains(port)) {
                return Some(port);
            }
        }
    }
    None
}

pub struct Port {
    handle: HANDLE,
    timeout: Cell<u32>,
}
// La poignée n'est utilisée que par le fil du périphérique, qui la possède.
unsafe impl Send for Port {}
impl Port {
    pub fn open(name: &str) -> Result<Self> {
        let handle = unsafe {
            CreateFileW(
                wide(&format!(r"\\.\{name}")).as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        ensure!(
            handle != INVALID_HANDLE_VALUE,
            "Port {name} inaccessible : {}",
            std::io::Error::last_os_error()
        );
        let port = Self {
            handle,
            timeout: Cell::new(0),
        };
        unsafe {
            SetupComm(handle, 64 * 1024, 64 * 1024);
            let mut dcb: DCB = std::mem::zeroed();
            dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
            ensure!(
                GetCommState(handle, &mut dcb) != 0,
                "Réglage du port {name} illisible"
            );
            dcb.BaudRate = 256_000;
            dcb.ByteSize = 8;
            dcb.Parity = NOPARITY;
            dcb.StopBits = ONESTOPBIT;
            const DTR_CONTROL_ENABLE: u32 = 1;
            const RTS_CONTROL_ENABLE: u32 = 1;
            // Mode binaire, DTR et RTS actifs, aucun contrôle de flux logiciel.
            dcb._bitfield = 1 | (DTR_CONTROL_ENABLE << 4) | (RTS_CONTROL_ENABLE << 12);
            ensure!(
                SetCommState(handle, &dcb) != 0,
                "Réglage du port {name} refusé"
            );
            PurgeComm(handle, PURGE_RXCLEAR | PURGE_TXCLEAR);
        }
        port.set_timeout(30)?;
        Ok(port)
    }
    fn set_timeout(&self, ms: u32) -> Result<()> {
        if self.timeout.get() == ms {
            return Ok(());
        }
        // Rend la main dès le premier octet reçu, ou après `ms` sans rien.
        let timeouts = COMMTIMEOUTS {
            ReadIntervalTimeout: u32::MAX,
            ReadTotalTimeoutMultiplier: u32::MAX,
            ReadTotalTimeoutConstant: ms,
            WriteTotalTimeoutMultiplier: 0,
            WriteTotalTimeoutConstant: 2000,
        };
        ensure!(
            unsafe { SetCommTimeouts(self.handle, &timeouts) } != 0,
            "Délais du port série refusés"
        );
        self.timeout.set(ms);
        Ok(())
    }
    pub fn read(&self, buffer: &mut [u8], timeout_ms: u32) -> Result<usize> {
        self.set_timeout(timeout_ms.max(1))?;
        let mut read = 0;
        let ok = unsafe {
            ReadFile(
                self.handle,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error()).context("Lecture du port série");
        }
        Ok(read as usize)
    }
    pub fn write(&self, data: &[u8]) -> Result<()> {
        let mut written = 0;
        let ok = unsafe {
            WriteFile(
                self.handle,
                data.as_ptr().cast(),
                data.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error()).context("Écriture du port série");
        }
        ensure!(
            written as usize == data.len(),
            "Écriture incomplète sur le port série"
        );
        Ok(())
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.handle) };
    }
}
