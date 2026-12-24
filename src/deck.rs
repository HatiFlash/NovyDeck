//! Deck branché : ouverture, écriture des images et lecture brute, quel que soit le modèle.
//! Le chemin du Fifine D6, seul validé sur le matériel, garde ses commandes d'origine.
use crate::devices::report::{self, Report};
use crate::devices::{
    self, elgato, loupedeck, mirabox, ulanzi, Address, DeckFix, Detection, DeviceModel, Family,
    ImageFormat, ImageSpec, InputEvent, InputState, Layout,
};
use crate::key_render::for_device as render_key_or_default;
use crate::model::Config;
use anyhow::{Context, Result};
use hidapi::{HidApi, HidDevice};
use std::{
    cell::{Cell, RefCell},
    sync::Arc,
    time::{Duration, Instant},
};

// Reconstruct packet length from the actual HID descriptor; never guess 512/1024.
pub fn output_report(desc: &[u8]) -> Result<(usize, u8)> {
    let (mut size, mut count, mut rid) = (0usize, 0usize, 0u8);
    let mut globals = Vec::new();
    let mut outputs = std::collections::BTreeMap::<u8, usize>::new();
    let mut i = 0;
    while i < desc.len() {
        let prefix = desc[i];
        i += 1;
        if prefix == 0xFE {
            anyhow::ensure!(i + 2 <= desc.len(), "Descripteur HID tronqué");
            let len = desc[i] as usize;
            i += 2 + len;
            continue;
        }
        let len = match prefix & 3 {
            3 => 4,
            n => n as usize,
        };
        anyhow::ensure!(i + len <= desc.len(), "Descripteur HID tronqué");
        let mut value = 0usize;
        for j in 0..len {
            value |= (desc[i + j] as usize) << (8 * j);
        }
        i += len;
        match prefix & 0xFC {
            0x74 => size = value,
            0x94 => count = value,
            0x84 => rid = value as u8,
            0xA4 => globals.push((size, count, rid)),
            0xB4 => {
                if let Some(g) = globals.pop() {
                    (size, count, rid) = g;
                }
            }
            0x90 => {
                *outputs.entry(rid).or_default() +=
                    size.checked_mul(count).context("Rapport HID trop long")?;
            }
            _ => {}
        }
    }
    let (&rid, &bits) = outputs
        .iter()
        .max_by_key(|(_, bits)| **bits)
        .context("Aucun rapport de sortie HID")?;
    let length = bits.div_ceil(8);
    anyhow::ensure!(
        [512, 1024].contains(&length),
        "Taille de rapport non prise en charge : {length}"
    );
    Ok((length, rid))
}

/// Commande BAT : longueur de l'image puis numéro de l'écran qui la reçoit.
fn bat_tail(model: &DeviceModel, index: usize, len: usize) -> Result<[u8; 8]> {
    anyhow::ensure!(len <= 65535, "Image trop lourde");
    let tag = mirabox::image_tag(model, index)
        .with_context(|| format!("Touche hors grille : {index}"))?;
    Ok([b'B', b'A', b'T', 0, 0, (len >> 8) as u8, len as u8, tag])
}

/// Image d'une touche ou d'un écran annexe, dans le format attendu par le deck.
/// Les tailles corrigées par le diagnostic remplacent celles du catalogue.
fn device_image(jpeg: &[u8], model: &DeviceModel, index: usize, fix: &DeckFix) -> Result<Vec<u8>> {
    if model.is_d6() {
        return Ok(jpeg.to_vec());
    }
    let mut spec = model
        .image_spec(index)
        .with_context(|| format!("Entrée sans écran : {index}"))?;
    let allowed = |size| devices::fix::SIZES.contains(&size);
    if index < model.keys as usize {
        if can_resize(model) && allowed(fix.size) {
            (spec.width, spec.height) = (fix.size, fix.size);
        }
    } else if can_resize_sides(model) && allowed(fix.side.0) && allowed(fix.side.1) {
        (spec.width, spec.height) = fix.side;
    }
    transform_image(jpeg, spec)
}
/// Seule une image JPEG de touche carrée peut changer de taille sans casser le protocole.
pub fn can_resize(model: &DeviceModel) -> bool {
    !model.is_d6()
        && model.layout.keys_have_screens()
        && model.image.format == ImageFormat::Jpeg
        && model.image.width == model.image.height
}
/// Colonne d'écrans des AKP153 : une seule dalle, dont les images carrées ne couvrent qu'une partie.
pub fn can_resize_sides(model: &DeviceModel) -> bool {
    model.layout == Layout::Akp153
}
fn transform_image(jpeg: &[u8], spec: ImageSpec) -> Result<Vec<u8>> {
    // key_render produces D6-oriented pixels (180 degrees). Undo that transform,
    // then apply the catalogue orientation; no re-encoding on the D6 path.
    let source = image::load_from_memory(jpeg)?.to_rgb8();
    let source = image::imageops::rotate180(&source);
    let mut out = fit(&source, spec.width.into(), spec.height.into());
    out = match spec.rotation {
        0 => out,
        90 => image::imageops::rotate90(&out),
        180 => image::imageops::rotate180(&out),
        270 => image::imageops::rotate270(&out),
        _ => anyhow::bail!("Rotation non prise en charge"),
    };
    if spec.mirror_x {
        out = image::imageops::flip_horizontal(&out);
    }
    if spec.mirror_y {
        out = image::imageops::flip_vertical(&out);
    }
    use image::{ExtendedColorType::Rgb8, ImageEncoder};
    let (width, height) = out.dimensions();
    let mut bytes = Vec::new();
    match spec.format {
        ImageFormat::Jpeg => image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 88)
            .encode(&out, width, height, Rgb8)?,
        ImageFormat::Bmp => {
            image::codecs::bmp::BmpEncoder::new(&mut bytes).encode(&out, width, height, Rgb8)?
        }
        ImageFormat::Png => image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(&out, width, height, Rgb8)?,
        ImageFormat::Rgb565 => {
            for pixel in out.pixels() {
                let [r, g, b] = pixel.0.map(u16::from);
                bytes.extend(((r >> 3) << 11 | (g >> 2) << 5 | b >> 3).to_le_bytes());
            }
        }
    }
    Ok(bytes)
}
/// Les zones allongées reçoivent la touche entière, jamais étirée. Chaque côté libre prolonge la
/// couleur du bord voisin : un fond, ou une bande en bas de la touche, va jusqu'au bout.
fn fit(source: &image::RgbImage, width: u32, height: u32) -> image::RgbImage {
    let side = width.min(height);
    let resized =
        |w, h| image::imageops::resize(source, w, h, image::imageops::FilterType::Lanczos3);
    if width == height {
        return resized(width, height);
    }
    let square = resized(side, side);
    let edge = |across: u32| {
        let mut sum = [0u32; 3];
        for along in 0..side {
            let (x, y) = if width > height {
                (across, along)
            } else {
                (along, across)
            };
            for (total, value) in sum.iter_mut().zip(square.get_pixel(x, y).0) {
                *total += u32::from(value);
            }
        }
        image::Rgb(sum.map(|total| (total / side) as u8))
    };
    let (before, after) = (edge(0), edge(side - 1));
    let mut out = image::RgbImage::from_fn(width, height, |x, y| {
        let first = if width > height {
            x < width / 2
        } else {
            y < height / 2
        };
        if first {
            before
        } else {
            after
        }
    });
    image::imageops::replace(
        &mut out,
        &square,
        i64::from((width - side) / 2),
        i64::from((height - side) / 2),
    );
    out
}

// Hardware hypothesis: a single BAT upload ends with STP, without CLE.
// Change this constant to UlendStp if the D6 firmware requires the full terminator.
#[derive(Clone, Copy)]
enum FrameEnd {
    Stp,
    UlendStp,
}
fn frame_end() -> FrameEnd {
    if std::env::var_os("NOVYDECK_D6_FRAME_ULEND").is_some() {
        FrameEnd::UlendStp
    } else {
        FrameEnd::Stp
    }
}

/// Logiciel d'un fabricant qui pilote le même deck en même temps que NovyDeck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VendorApp {
    Fifine,
    StreamDock,
    Ulanzi,
}
impl VendorApp {
    fn from_process(name: &str) -> Option<Self> {
        let name = name.to_lowercase();
        if name.contains("fifine") && name.contains("deck") {
            return Some(Self::Fifine);
        }
        // Noms exacts seulement : les outils annexes (« streamdockSwitchAudio ») sont sans effet.
        let bare: String = name
            .trim_end_matches(".exe")
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        match bare.as_str() {
            "streamdock" | "streamdockajazz" => Some(Self::StreamDock),
            "ulanzideck" => Some(Self::Ulanzi),
            _ => None,
        }
    }
    /// Un logiciel ne gêne que les decks qu'il sait piloter.
    fn drives(self, model: &DeviceModel) -> bool {
        match self {
            Self::Fifine => model.is_d6(),
            Self::StreamDock => model.family == Family::Mirabox && !model.is_d6(),
            Self::Ulanzi => model.family == Family::Ulanzi,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Fifine => "FIFINE Control Deck",
            Self::StreamDock => "Stream Dock",
            Self::Ulanzi => "Ulanzi Deck",
        }
    }
}
fn running_vendor_apps() -> Vec<VendorApp> {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::*,
    };
    let mut found = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return found;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut entry);
        while ok != 0 {
            let n = entry
                .szExeFile
                .iter()
                .position(|&u| u == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..n]);
            found.extend(VendorApp::from_process(&name));
            ok = Process32NextW(snap, &mut entry);
        }
        CloseHandle(snap);
    }
    found
}
/// Logiciels de fabricants ouverts, pour le rapport du diagnostic.
pub fn vendor_names() -> Vec<&'static str> {
    running_vendor_apps()
        .into_iter()
        .map(VendorApp::name)
        .collect()
}
pub fn vendor_running() -> bool {
    running_vendor_apps().contains(&VendorApp::Fifine)
}
/// Logiciel du fabricant ouvert et susceptible d'écrire sur ce deck.
pub fn vendor_conflict(model: &DeviceModel) -> Option<VendorApp> {
    running_vendor_apps()
        .into_iter()
        .find(|app| app.drives(model))
}

/// Liaison physique avec le deck.
enum Link {
    Hid {
        device: HidDevice,
        rid: u8,
    },
    Serial {
        port: crate::serial::Port,
        received: RefCell<Vec<u8>>,
        transaction: Cell<u8>,
    },
    /// Rapports conservés tels qu'ils partiraient, pour vérifier les séquences sans matériel.
    #[cfg(test)]
    Recorder(RefCell<Vec<Vec<u8>>>),
}

/// Résultat d'un affichage complet : avertissements, délai du premier lot animé, faces finales.
pub type Applied = (Vec<String>, Option<u128>, Option<Vec<(usize, Vec<u8>)>>);

pub struct Deck {
    link: Link,
    pub packet: usize,
    pub log: Option<Arc<Report>>,
    pub inputs: Cell<u8>,
    pub model: &'static DeviceModel,
    pub state: InputState,
    /// Identifiants lus sur l'appareil ; le modèle peut être imposé par une correction.
    pub usb: (u16, u16),
    pub fix: RefCell<DeckFix>,
    /// L'initialisation propre au modèle a déjà eu lieu.
    ready: Cell<bool>,
    side_sent: Cell<u64>,
}
impl Drop for Deck {
    fn drop(&mut self) {
        if let Link::Serial { port, .. } = &self.link {
            let _ = port.write(loupedeck::CLOSE);
        }
    }
}
impl Deck {
    fn new(
        link: Link,
        packet: usize,
        model: &'static DeviceModel,
        log: Option<Arc<Report>>,
    ) -> Self {
        Self {
            link,
            packet,
            log,
            inputs: Cell::new(0),
            model,
            state: InputState::default(),
            usb: (model.vid, model.pid),
            fix: RefCell::default(),
            ready: Cell::new(false),
            side_sent: Cell::new(0),
        }
    }
    #[cfg(test)]
    pub fn recorder(model: &'static DeviceModel) -> Self {
        let link = Link::Recorder(RefCell::default());
        Self::new(link, model.packet_len as usize, model, None)
    }
    #[cfg(test)]
    pub fn recorded(&self) -> Vec<Vec<u8>> {
        match &self.link {
            Link::Recorder(sent) => sent.take(),
            _ => unreachable!("deck réel dans un test"),
        }
    }
    pub fn note(&self, line: &str) {
        if let Some(log) = &self.log {
            log.log(line);
        }
    }

    // --- Écriture brute ---

    fn report(&self, payload: &[u8]) -> Result<()> {
        anyhow::ensure!(payload.len() <= self.packet, "Rapport trop long");
        let rid = match &self.link {
            Link::Hid { rid, .. } => *rid,
            _ => 0,
        };
        // Elgato reports already start with their report ID (0x02) and fill the whole output
        // report: Windows rejects any other length (error 87), so they are written as-is.
        let start = usize::from(self.model.family != Family::Elgato);
        let mut data = vec![0u8; self.packet + start];
        data[start..start + payload.len()].copy_from_slice(payload);
        if start == 1 {
            data[0] = rid;
        }
        let device = match &self.link {
            Link::Hid { device, .. } => device,
            Link::Serial { .. } => anyhow::bail!("Rapport HID sur une liaison série"),
            #[cfg(test)]
            Link::Recorder(sent) => {
                sent.borrow_mut().push(data);
                return Ok(());
            }
        };
        // windows-native reports 0 for a synchronously completed WriteFile.
        let n = device.write(&data).inspect_err(|e| {
            self.note(&format!(
                "Erreur écriture HID : {e} ; code Windows {:?}",
                std::io::Error::last_os_error().raw_os_error()
            ));
        })?;
        anyhow::ensure!(
            n == 0 || n == data.len(),
            "Rapport HID partiellement envoyé"
        );
        Ok(())
    }
    fn reports(&self, reports: Vec<Vec<u8>>) -> Result<()> {
        reports.iter().try_for_each(|report| self.report(report))
    }
    fn command(&self, tail: &[u8]) -> Result<()> {
        let mut data = b"CRT\0\0".to_vec();
        data.extend(tail);
        self.note(&format!(
            "Commande {} : {}",
            String::from_utf8_lossy(&tail[..tail.len().min(3)]),
            report::hex(&data[..data.len().min(16)])
        ));
        self.report(&data)
    }
    fn feature(&self, bytes: &[u8]) -> Result<()> {
        match &self.link {
            Link::Hid { device, .. } => device
                .send_feature_report(bytes)
                .context("Rapport de fonctionnalité Elgato refusé"),
            Link::Serial { .. } => anyhow::bail!("Rapport HID sur une liaison série"),
            #[cfg(test)]
            Link::Recorder(sent) => {
                sent.borrow_mut().push(bytes.to_vec());
                Ok(())
            }
        }
    }
    fn serial(&self, messages: impl FnOnce(u8) -> Result<Vec<Vec<u8>>>) -> Result<()> {
        match &self.link {
            Link::Serial {
                port, transaction, ..
            } => {
                let messages = messages(transaction.get())?;
                transaction.set(transaction.get().wrapping_add(messages.len() as u8));
                messages.iter().try_for_each(|message| port.write(message))
            }
            #[cfg(test)]
            Link::Recorder(sent) => {
                sent.borrow_mut().extend(messages(1)?);
                Ok(())
            }
            Link::Hid { .. } => anyhow::bail!("Message série sur une liaison HID"),
        }
    }
    fn pause(&self, ms: u64) {
        #[cfg(test)]
        if matches!(self.link, Link::Recorder(_)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(ms));
    }

    // --- Lecture ---

    /// Prochain rapport reçu, ou 0 octet si rien n'arrive avant `timeout_ms`.
    pub fn read(&self, data: &mut [u8], timeout_ms: i32) -> Result<usize> {
        match &self.link {
            Link::Hid { device, .. } => Ok(device.read_timeout(data, timeout_ms)?),
            Link::Serial { port, received, .. } => {
                let mut received = received.borrow_mut();
                let mut frame = loupedeck::next_frame(&mut received);
                if frame.is_none() {
                    let n = port.read(data, timeout_ms as u32)?;
                    received.extend(&data[..n]);
                    frame = loupedeck::next_frame(&mut received);
                }
                let frame = frame.unwrap_or_default();
                let n = frame.len().min(data.len());
                data[..n].copy_from_slice(&frame[..n]);
                Ok(n)
            }
            #[cfg(test)]
            Link::Recorder(_) => Ok(0),
        }
    }
    pub fn decode(&self, data: &[u8], testing: bool) -> Vec<InputEvent> {
        let decoded = devices::decode(self.model, data, &self.state, testing);
        self.fix.borrow().events(data, decoded)
    }

    fn straighten<'a>(&self, jpeg: &'a [u8]) -> Result<std::borrow::Cow<'a, [u8]>> {
        let fix = self.fix.borrow();
        Ok(if fix.changes_images() {
            fix.straighten(jpeg)?.into()
        } else {
            jpeg.into()
        })
    }

    // --- Commandes communes ---

    /// Sans effet sur une commande sans écran.
    pub fn set_key_image(&self, idx: usize, jpeg: &[u8]) -> Result<()> {
        if idx >= self.model.displays() {
            return Ok(());
        }
        let started = Instant::now();
        let (idx, pause) = {
            let fix = self.fix.borrow();
            let screen = fix.screen(idx).min(self.model.displays() - 1);
            (screen, fix.pause)
        };
        let data = device_image(&self.straighten(jpeg)?, self.model, idx, &self.fix.borrow())?;
        let size = data.len();
        let result = match self.model.family {
            Family::Elgato => self.reports(elgato::image_reports(self.model, idx, &data)?),
            Family::Ulanzi => self.reports(ulanzi::buttons(self.model, &[(idx, data)], false)?),
            Family::Loupedeck => self.serial(|transaction| {
                Ok(loupedeck::image(self.model, idx, &data, transaction)?.to_vec())
            }),
            Family::Mirabox => (|| {
                self.command(&bat_tail(self.model, idx, data.len())?)?;
                data.chunks(self.packet)
                    .try_for_each(|chunk| self.report(chunk))?;
                // The D6 diagnostic override must never send ULEND to unrelated decks.
                if self.model.is_d6() && matches!(frame_end(), FrameEnd::UlendStp) {
                    self.command(b"ULEND")?;
                }
                self.command(b"STP")
            })(),
        };
        if result.is_ok() {
            self.note_first_side_send(idx);
        }
        if pause > 0 {
            self.pause(pause.into());
        }
        self.note(&format!(
            "Image {} : {size} octets en {} ms ; résultat {:?}",
            self.model.badge(idx),
            started.elapsed().as_millis(),
            result.as_ref().err().map(ToString::to_string)
        ));
        result
    }
    fn note_first_side_send(&self, idx: usize) {
        let Some(surface) = self.model.surface(idx) else {
            return;
        };
        let mask = 1u64 << idx;
        if self.side_sent.get() & mask == 0 {
            self.side_sent.set(self.side_sent.get() | mask);
            let target = match surface.address {
                Address::Tag(tag) => format!("BAT {tag}"),
                other => format!("{other:?}"),
            };
            self.note(&format!(
                "Premier envoi latéral {} : {target}",
                self.model.badge(idx)
            ));
        }
    }
    pub fn set_brightness(&self, value: u8) -> Result<()> {
        match self.model.family {
            Family::Elgato => self.feature(&elgato::brightness(self.model, value)),
            Family::Ulanzi => self.reports(ulanzi::brightness(value)),
            Family::Loupedeck => {
                self.serial(|transaction| Ok(vec![loupedeck::brightness(value, transaction)]))
            }
            Family::Mirabox => self.command(&[b'L', b'I', b'G', 0, 0, value.min(100)]),
        }
    }
    /// Intervalle entre deux signes de vie ; sans eux, certains decks reprennent la main.
    pub fn keepalive_every(&self) -> Option<Duration> {
        match (self.model.family, self.model.layout) {
            (_, Layout::Galleon) => Some(Duration::from_millis(500)),
            (_, Layout::N1) => Some(Duration::from_secs(2)),
            (Family::Mirabox, _) => Some(Duration::from_secs(8)),
            // La petite fenêtre affiche l'heure à la seconde.
            (Family::Ulanzi, _) => Some(Duration::from_secs(1)),
            _ => None,
        }
    }
    pub fn keepalive(&self) -> Result<()> {
        match self.model.family {
            Family::Mirabox => self.command(b"CONNECT"),
            Family::Elgato if self.model.layout == Layout::Galleon => {
                let mut ping = vec![3, 0x27];
                ping.resize(32, 0);
                self.feature(&ping)
            }
            Family::Ulanzi => {
                let now = unsafe {
                    let mut now = std::mem::zeroed();
                    windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut now);
                    now
                };
                self.reports(ulanzi::clock(now.wHour, now.wMinute, now.wSecond))
            }
            _ => Ok(()),
        }
    }

    // --- Affichage complet ---

    /// Première mise en route d'un Mirabox autre que le D6.
    fn initialize_mirabox(&self, brightness: u8) -> Result<()> {
        // Decks combinés à un autre appareil : passer d'abord en mode « Stream Dock ».
        let mode = match self.model.layout {
            Layout::N1 => Some(0x33),
            Layout::H1Pro => Some(0x32),
            _ => None,
        };
        if let Some(mode) = mode {
            self.pause(150);
            self.command(b"CONNECT")?;
            self.pause(300);
            self.command(b"CONNECT")?;
            self.command(&[b'M', b'O', b'D', 0, 0, mode])?;
            self.pause(300);
        }
        self.command(b"DIS")?;
        self.set_brightness(brightness)?;
        self.command(&[b'C', b'L', b'E', 0, 0, 0, 0xFF])?;
        if mode.is_some() {
            self.pause(200);
        }
        if self.model.protocol != devices::Protocol::MiraboxV1 {
            self.command(b"STP")?;
        }
        if mode.is_some() {
            self.pause(300);
            self.command(b"CONNECT")?;
        }
        Ok(())
    }
    pub fn apply(&self, c: &Config) -> Result<Vec<String>> {
        self.apply_with_pop(c, false)
            .map(|(warnings, _, _)| warnings)
    }
    pub fn apply_with_pop(&self, c: &Config, pop: bool) -> Result<Applied> {
        c.validate()?;
        // Prepare all images first; one broken file falls back to its built-in icon.
        let font = crate::key_render::font()?;
        let rendered = c
            .keys()
            .iter()
            .take(self.model.displays())
            .map(|k| render_key_or_default(k, c.image_size, &font))
            .collect::<Result<Vec<_>>>()?;
        let (images, warnings): (Vec<_>, Vec<_>) = rendered.into_iter().unzip();
        let warnings = warnings.into_iter().flatten().collect();
        if !self.model.is_d6() {
            self.apply_other(c, &images)?;
            return Ok((warnings, None, None));
        }
        let final_faces = pop.then(|| images.iter().cloned().enumerate().collect());
        let images = crate::device::initialization_images(images, pop)?;
        self.command(b"DIS")?;
        self.set_brightness(c.brightness)?;
        self.note("Commande HAN : 48 41 4E");
        self.report(b"HAN")?;
        self.command(&[b'C', b'L', b'E', 0, 0, 0, 0xFF])?;
        for (idx, jpeg) in images.iter().enumerate() {
            let jpeg = self.straighten(jpeg)?;
            let screen = self.fix.borrow().screen(idx);
            self.command(&bat_tail(self.model, screen, jpeg.len())?)?;
            let started = Instant::now();
            for chunk in jpeg.chunks(self.packet) {
                self.report(chunk)?;
            }
            self.note(&format!(
                "Image initialisation touche {} : {} octets en {} ms",
                idx + 1,
                jpeg.len(),
                started.elapsed().as_millis()
            ));
        }
        self.command(b"ULEND")?;
        self.command(b"STP")?;
        let initialized = Instant::now();
        if pop {
            // Dispatch the zero-scale batch before waiting for UI's Applied event.
            self.upload(images.into_iter().enumerate())?;
        }
        Ok((
            warnings,
            pop.then(|| initialized.elapsed().as_millis()),
            final_faces,
        ))
    }
    /// Tous les écrans sont réécrits à chaque passage : l'effacement n'a lieu qu'une fois.
    fn apply_other(&self, c: &Config, images: &[Vec<u8>]) -> Result<()> {
        let first = !self.ready.get();
        if self.model.family == Family::Mirabox && first {
            self.initialize_mirabox(c.brightness)?;
        } else {
            if self.model.layout == Layout::Galleon && first {
                self.keepalive()?;
                self.pause(200);
            }
            self.set_brightness(c.brightness)?;
        }
        self.ready.set(true);
        if self.model.family == Family::Ulanzi {
            let icons = images
                .iter()
                .enumerate()
                .map(|(idx, jpeg)| {
                    let fix = self.fix.borrow();
                    let screen = fix.screen(idx);
                    let image = device_image(&self.straighten(jpeg)?, self.model, screen, &fix)?;
                    Ok((screen, image))
                })
                .collect::<Result<Vec<_>>>()?;
            return self.reports(ulanzi::buttons(self.model, &icons, true)?);
        }
        for (idx, jpeg) in images.iter().enumerate() {
            self.set_key_image(idx, jpeg)?;
        }
        Ok(())
    }
    pub fn upload(&self, images: impl IntoIterator<Item = (usize, Vec<u8>)>) -> Result<()> {
        for (index, jpeg) in images {
            self.set_key_image(index, &jpeg)?;
        }
        Ok(())
    }

    // --- Ouverture ---

    pub fn open() -> Result<Self> {
        Self::open_with_report(None, &[])
    }
    pub fn open_with_report(log: Option<Arc<Report>>, fixes: &[DeckFix]) -> Result<Self> {
        let note = |line: String| {
            if let Some(log) = &log {
                log.log(&line);
            }
        };
        let api = HidApi::new()?;
        if let Some(log) = &log {
            log.inventory(&api);
        }
        let infos: Vec<_> = api.device_list().collect();
        let candidates: Vec<_> = infos
            .iter()
            .map(|d| devices::HidInfo {
                vid: d.vendor_id(),
                pid: d.product_id(),
                usage_page: d.usage_page(),
                usage: d.usage(),
                interface: d.interface_number(),
                product: d.product_string().map(str::to_owned),
                manufacturer: d.manufacturer_string().map(str::to_owned),
                path: d.path().to_string_lossy().into_owned(),
            })
            .collect();
        let mut matches: Vec<_> = devices::detect_with(&candidates, fixes)
            .into_iter()
            .filter_map(|item| match item {
                Detection::Matched { info, model } => Some((Some(info), model)),
                Detection::UnknownCandidate { .. } => None,
            })
            .collect();
        let forced_serial = fixes
            .iter()
            .filter_map(|fix| Some(((fix.vid, fix.pid), fix.forced()?)));
        let serial_model = forced_serial
            .chain(devices::MODELS.iter().map(|m| ((m.vid, m.pid), m)))
            .filter(|(_, model)| model.family == Family::Loupedeck)
            .find_map(|(usb, model)| Some((crate::serial::find_port(usb.0, usb.1)?, model, usb)));
        matches.extend(serial_model.iter().map(|(_, model, _)| (None, *model)));
        // Verified devices take priority regardless of enumeration order. A deck may expose
        // several vendor collections: the documented one comes first.
        matches.sort_by_key(|(info, model)| {
            let documented = info
                .as_ref()
                .is_some_and(|info| info.usage_page == 0xffa0 && info.usage == 1);
            let chosen = info.as_ref().is_some_and(|info| {
                fixes
                    .iter()
                    .any(|fix| fix.model == model.id && (fix.vid, fix.pid) == (info.vid, info.pid))
            });
            (!chosen, !model.verified, model.id, !documented)
        });
        matches.dedup_by_key(|(_, model)| model.id);
        for (_, model) in matches.iter().skip(1) {
            note(format!(
                "Autre périphérique compatible ignoré : {} {:04X}:{:04X}{}",
                model.name,
                model.vid,
                model.pid,
                experimental(model)
            ));
        }
        let (chosen, model) = matches
            .first()
            .context(crate::i18n::tr("Aucun périphérique compatible détecté"))?;
        let model = *model;
        if let Some(app) = vendor_conflict(model) {
            anyhow::bail!(crate::i18n::trf(
                "Ferme {app}, y compris son icône près de l’horloge",
                &[("app", &app.name())],
            ));
        }
        note(format!(
            "Pilote sélectionné : {}{} ; {} touches {}×{} ; {} entrées ; protocole {:?}",
            model.name,
            experimental(model),
            model.keys,
            model.rows,
            model.cols,
            model.inputs(),
            model.protocol
        ));
        let Some(chosen) = chosen else {
            let (port, _, usb) = serial_model.context("Port série disparu pendant la détection")?;
            note(format!("Liaison série sur {port}"));
            let link = open_serial(&port)?;
            let deck = Self::new(link, model.packet_len as usize, model, log);
            return Ok(deck.with_fix(usb, fixes));
        };
        let info = infos
            .iter()
            .find(|d| d.path().to_string_lossy() == chosen.path)
            .context("Interface HID disparue pendant la détection")?;
        let device = info
            .open_device(&api)
            .inspect_err(|e| {
                note(format!(
                    "Ouverture HID refusée : {e} ; code Windows {:?}",
                    std::io::Error::last_os_error().raw_os_error()
                ))
            })
            .context(crate::i18n::tr("Accès au périphérique impossible"))?;
        let mut descriptor = [0u8; 4096];
        let n = device.get_report_descriptor(&mut descriptor)?;
        let (packet, rid) = if model.family == Family::Elgato {
            (model.packet_len as usize, 0)
        } else {
            output_report(&descriptor[..n])?
        };
        note(format!("Rapport sortie={packet} octets, ID={rid} ; tampon entrée=2048 octets ; descripteur={n} octets"));
        if !model.is_d6() && packet != model.packet_len as usize {
            // Windows n'accepte que la longueur du descripteur : elle prime sur le catalogue.
            note(format!(
                "{} : {} octets par rapport attendus, {packet} annoncés",
                model.name, model.packet_len
            ));
        }
        if model.family == Family::Elgato {
            let (id, len, _) = elgato::firmware_layout(model);
            let mut buf = vec![0; len];
            buf[0] = id;
            note(match device.get_feature_report(&mut buf) {
                Ok(n) => format!(
                    "Firmware Elgato : {}",
                    elgato::firmware(model, &buf[..n])
                        .unwrap_or_else(|| "réponse non décodable".into())
                ),
                Err(e) => format!("Firmware Elgato indisponible : {e}"),
            });
        }
        let deck = Self::new(Link::Hid { device, rid }, packet, model, log);
        Ok(deck.with_fix((chosen.vid, chosen.pid), fixes))
    }
    fn with_fix(mut self, usb: (u16, u16), fixes: &[DeckFix]) -> Self {
        self.usb = usb;
        if let Some(fix) = fixes.iter().find(|fix| (fix.vid, fix.pid) == usb) {
            if !fix.is_empty() {
                self.note(&format!("Correction du diagnostic appliquée : {fix:?}"));
            }
            self.set_fix(fix.clone());
        }
        self
    }
    /// Efface tous les écrans : une image plus petite laisse voir les bords de la précédente.
    pub fn clear(&self) -> Result<()> {
        if self.model.family == Family::Mirabox && !self.model.is_d6() {
            self.command(&[b'C', b'L', b'E', 0, 0, 0, 0xFF])?;
            self.command(b"STP")?;
        }
        Ok(())
    }
    pub fn set_fix(&self, fix: DeckFix) {
        self.state.announces.set(fix.releases);
        *self.fix.borrow_mut() = fix;
    }
    /// Ce que l'appareil dit de lui-même, pour le rapport du diagnostic. Lecture seule ; aucun
    /// numéro de série n'est demandé.
    pub fn identity(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "Pilote : {} ({}) ; protocole {:?} ; {} octets par rapport",
            self.model.name, self.model.id, self.model.protocol, self.packet
        )];
        let Link::Hid { device, .. } = &self.link else {
            lines.push("Liaison : port série".into());
            return lines;
        };
        let mut descriptor = [0u8; 4096];
        match device.get_report_descriptor(&mut descriptor) {
            Ok(n) => {
                let descriptor = &descriptor[..n.min(4096)];
                lines.extend(devices::checkup::reports(descriptor));
                lines.push(format!("Descripteur HID : {}", report::hex(descriptor)));
            }
            Err(e) => lines.push(format!("Descripteur HID indisponible : {e}")),
        }
        // Version interne : rapport 1 chez Mirabox et AJAZZ, propre au modèle chez Elgato.
        let (id, len) = match self.model.family {
            Family::Elgato => {
                let (id, len, _) = elgato::firmware_layout(self.model);
                (id, len)
            }
            Family::Mirabox if !self.model.is_d6() => (1, 32),
            _ => return lines,
        };
        let mut data = vec![0; len];
        data[0] = id;
        lines.push(match device.get_feature_report(&mut data) {
            Ok(n) => {
                let data = &data[..n.min(len)];
                let text = if self.model.family == Family::Elgato {
                    elgato::firmware(self.model, data)
                } else {
                    devices::checkup::printable(data)
                };
                match text {
                    Some(text) => format!("Version interne : {text}"),
                    None => format!("Version interne illisible : {}", report::hex(data)),
                }
            }
            Err(e) => format!("Version interne indisponible : {e}"),
        });
        lines
    }
}
fn experimental(model: &DeviceModel) -> &'static str {
    if model.verified {
        ""
    } else {
        " (expérimental, non vérifié sur matériel)"
    }
}
fn open_serial(name: &str) -> Result<Link> {
    let port = crate::serial::Port::open(name)?;
    port.write(loupedeck::UPGRADE)?;
    let started = Instant::now();
    let mut received = Vec::new();
    let reply = loupedeck::UPGRADE_REPLY;
    while !received.windows(reply.len()).any(|window| window == reply) {
        anyhow::ensure!(
            started.elapsed() < Duration::from_secs(2),
            "{name} : le deck ne répond pas à l’ouverture de la liaison"
        );
        let mut data = [0u8; 256];
        let n = port.read(&mut data, 100)?;
        received.extend(&data[..n]);
    }
    Ok(Link::Serial {
        port,
        received: RefCell::new(received),
        transaction: Cell::new(1),
    })
}

#[cfg(test)]
#[path = "deck_tests.rs"]
mod tests;
