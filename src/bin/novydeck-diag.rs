//! Read-only HID inventory and optional 30-second input capture; never sends output/feature reports.
use hidapi::HidApi;
use std::{
    fmt::Write as _,
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

fn run() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let capture = match args.next().as_deref() {
        None | Some("--diag-devices") => None,
        Some("--diag-keys") => {
            let id = args.next().ok_or("usage: novydeck-diag.exe --diag-keys VID:PID (hex)")?;
            let (vid, pid) = id.split_once(':').ok_or("expected VID:PID in hex")?;
            Some((u16::from_str_radix(vid, 16)?, u16::from_str_radix(pid, 16)?))
        }
        _ => return Err("usage: novydeck-diag.exe [--diag-devices | --diag-keys VID:PID]; --diag-test-image is not implemented".into()),
    };
    if args.next().is_some() {
        return Err("unexpected extra argument".into());
    }
    let desktop = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .ok_or("USERPROFILE unavailable")?
        .join("Desktop");
    if !desktop.is_dir() {
        return Err("Desktop unavailable (possibly redirected): no file written".into());
    }
    let path = desktop.join(format!("novydeck-hid-diag-{}.txt", std::process::id()));
    let api = HidApi::new()?;
    let mut log = String::from("NovyDeck read-only HID diagnostic. Review before sharing. Serial numbers and paths are masked.\n");
    let mut selected = None;
    for info in api.device_list() {
        let vid = info.vendor_id();
        let pid = info.product_id();
        let _ = writeln!(log, "VID={vid:04X} PID={pid:04X} usage_page={:04X} usage={:04X} interface={} product={:?} manufacturer={:?} serial={} path=[masked]", info.usage_page(), info.usage(), info.interface_number(), info.product_string(), info.manufacturer_string(), if info.serial_number().is_some() { "[masked]" } else { "[absent]" });
        // Open only known deck vendors, not arbitrary mice/keyboards or protected HID devices.
        // Clones on generic vendor IDs are recognised by the deck-specific usage page.
        if matches!(vid, 0x0300 | 0x5548 | 0x3142 | 0x6602 | 0x6603 | 0x0fd9)
            || (vid, pid) == (0x2207, 0x0019)
            || (info.usage_page(), info.usage()) == (0xffa0, 1)
        {
            match info.open_device(&api) {
                Ok(device) => {
                    let mut descriptor = [0u8; 4096];
                    match device.get_report_descriptor(&mut descriptor) {
                        Ok(n) => {
                            let _ = writeln!(
                                log,
                                "  descriptor ({} bytes): {}",
                                n,
                                hex(&descriptor[..n])
                            );
                        }
                        Err(e) => {
                            let _ = writeln!(log, "  descriptor unavailable: {e}");
                        }
                    }
                    if capture == Some((vid, pid))
                        && selected.is_none()
                        && info.usage_page() >= 0xff00
                    {
                        selected = Some(device);
                    }
                }
                Err(e) => {
                    let _ = writeln!(log, "  open unavailable: {e}");
                }
            }
        }
    }
    if let Some((vid, pid)) = capture {
        let _ = writeln!(
            log,
            "30-second raw input capture for {vid:04X}:{pid:04X} (no output reports):"
        );
        if let Some(device) = selected {
            let start = Instant::now();
            let mut buffer = [0u8; 2048];
            while start.elapsed() < Duration::from_secs(30) {
                match device.read_timeout(&mut buffer, 250) {
                    Ok(n) if n > 0 => {
                        let _ = writeln!(
                            log,
                            "  +{}ms {}",
                            start.elapsed().as_millis(),
                            hex(&buffer[..n])
                        );
                    }
                    Ok(_) => {}
                    Err(e) => {
                        let _ = writeln!(log, "  read error: {e}");
                        break;
                    }
                }
            }
        } else {
            let _ = writeln!(
                log,
                "  compatible vendor-defined interface not found/openable"
            );
        }
    }
    fs::write(&path, log)?;
    Ok(path)
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    match run() {
        Ok(path) => println!("Log: {}", path.display()),
        Err(e) => {
            eprintln!("Diagnostic failed: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn descriptor_hex_encoding_is_lossless() {
        assert_eq!(super::hex(&[0x00, 0xff, 0x45]), "00 FF 45");
    }
}
