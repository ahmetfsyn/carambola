//! X11 display discovery, screen capture, and shortcut helpers.

use crate::core::{
    display::{
        select_display, select_display_at_point, DisplayMetadata, PhysicalBounds, PhysicalPoint,
    },
    frame::CapturedFrame,
    hotkey::{HotkeyConfig, MOD_ALT, MOD_CONTROL, MOD_SHIFT},
};
use x11rb::{
    connection::Connection,
    protocol::{
        randr::ConnectionExt as RandrExt,
        xproto::{
            AtomEnum, ConnectionExt as XprotoExt, GrabMode, ImageFormat, ImageOrder, Keycode,
            ModMask, Window,
        },
    },
    rust_connection::RustConnection,
};

const DEFAULT_DPI: u32 = 96;

pub(super) fn connect() -> Result<(RustConnection, usize), String> {
    RustConnection::connect(None)
        .map_err(|error| format!("Could not connect to the X11 display: {error}"))
}

pub(super) fn root_window(
    connection: &RustConnection,
    screen_num: usize,
) -> Result<Window, String> {
    connection
        .setup()
        .roots
        .get(screen_num)
        .map(|screen| screen.root)
        .ok_or_else(|| "The X11 display reported no root window".into())
}

fn parse_xft_dpi(resources: &str) -> Option<u32> {
    resources.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        if key.trim() != "Xft.dpi" {
            return None;
        }
        let dpi = value.trim().parse::<f64>().ok()?;
        if !dpi.is_finite() || !(48.0..=768.0).contains(&dpi) {
            return None;
        }
        Some(dpi.round() as u32)
    })
}

fn read_xft_dpi(connection: &RustConnection, root: Window) -> Option<u32> {
    let atom = connection
        .intern_atom(false, b"RESOURCE_MANAGER")
        .ok()?
        .reply()
        .ok()?
        .atom;
    let reply = connection
        .get_property(false, root, atom, AtomEnum::STRING, 0, 1024)
        .ok()?
        .reply()
        .ok()?;
    let resources = String::from_utf8_lossy(&reply.value);
    parse_xft_dpi(&resources)
}

fn monitor_dpi(
    xft_dpi: Option<u32>,
    width_in_millimeters: u32,
    height_in_millimeters: u32,
    width: u16,
    height: u16,
) -> u32 {
    if let Some(dpi) = xft_dpi {
        return dpi;
    }
    let horizontal = (width_in_millimeters > 0)
        .then(|| f64::from(width) * 25.4 / f64::from(width_in_millimeters));
    let vertical = (height_in_millimeters > 0)
        .then(|| f64::from(height) * 25.4 / f64::from(height_in_millimeters));
    match (horizontal, vertical) {
        (Some(x), Some(y)) => {
            let dpi = (x + y) / 2.0;
            if dpi.is_finite() && (60.0..=384.0).contains(&dpi) {
                dpi.round() as u32
            } else {
                DEFAULT_DPI
            }
        }
        (Some(dpi), None) | (None, Some(dpi)) if (60.0..=384.0).contains(&dpi) => {
            dpi.round() as u32
        }
        _ => DEFAULT_DPI,
    }
}

fn fallback_display(
    connection: &RustConnection,
    screen_num: usize,
    xft_dpi: Option<u32>,
) -> Result<DisplayMetadata, String> {
    let screen = connection
        .setup()
        .roots
        .get(screen_num)
        .ok_or_else(|| "The X11 display reported no screen".to_string())?;
    let bounds = PhysicalBounds::new(
        0,
        0,
        i32::from(screen.width_in_pixels),
        i32::from(screen.height_in_pixels),
    )
    .map_err(str::to_owned)?;
    let dpi = monitor_dpi(
        xft_dpi,
        screen.width_in_millimeters.into(),
        screen.height_in_millimeters.into(),
        screen.width_in_pixels,
        screen.height_in_pixels,
    );
    DisplayMetadata::new("X11-SCREEN".into(), bounds, dpi, true).map_err(str::to_owned)
}

fn enumerate_displays_with_connection(
    connection: &RustConnection,
    screen_num: usize,
) -> Result<Vec<DisplayMetadata>, String> {
    let root = root_window(connection, screen_num)?;
    let xft_dpi = read_xft_dpi(connection, root);
    let monitors = match connection.randr_get_monitors(root, true) {
        Ok(cookie) => cookie
            .reply()
            .map(|reply| reply.monitors)
            .unwrap_or_default(),
        Err(_) => Vec::new(),
    };
    if monitors.is_empty() {
        return Ok(vec![fallback_display(connection, screen_num, xft_dpi)?]);
    }

    let mut displays = Vec::with_capacity(monitors.len());
    for (index, monitor) in monitors.iter().enumerate() {
        let bounds = PhysicalBounds::new(
            i32::from(monitor.x),
            i32::from(monitor.y),
            i32::from(monitor.x) + i32::from(monitor.width),
            i32::from(monitor.y) + i32::from(monitor.height),
        )
        .map_err(str::to_owned)?;
        let monitor_name = connection
            .get_atom_name(monitor.name)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|reply| String::from_utf8_lossy(&reply.name).trim().to_owned())
            .filter(|name| !name.is_empty());
        let output_name = monitor
            .outputs
            .first()
            .copied()
            .and_then(|output| {
                connection
                    .randr_get_output_info(output, x11rb::CURRENT_TIME)
                    .ok()?
                    .reply()
                    .ok()
                    .map(|info| String::from_utf8_lossy(&info.name).trim().to_owned())
            })
            .filter(|name| !name.is_empty());
        let id = monitor_name
            .or(output_name)
            .unwrap_or_else(|| format!("X11-MONITOR-{}", index + 1));
        let dpi = monitor_dpi(
            xft_dpi,
            monitor.width_in_millimeters,
            monitor.height_in_millimeters,
            monitor.width,
            monitor.height,
        );
        displays
            .push(DisplayMetadata::new(id, bounds, dpi, monitor.primary).map_err(str::to_owned)?);
    }
    if !displays.iter().any(|display| display.is_primary) {
        let first = displays
            .iter()
            .min_by(|left, right| {
                left.bounds
                    .top
                    .cmp(&right.bounds.top)
                    .then_with(|| left.bounds.left.cmp(&right.bounds.left))
                    .then_with(|| left.id.cmp(&right.id))
            })
            .cloned()
            .ok_or_else(|| "The X11 display reported no usable monitors".to_string())?;
        let primary =
            DisplayMetadata::new(first.id.clone(), first.bounds, first.effective_dpi, true)
                .map_err(str::to_owned)?;
        if let Some(slot) = displays.iter_mut().find(|display| display.id == first.id) {
            *slot = primary;
        }
    }
    displays.sort_by(|left, right| {
        right
            .is_primary
            .cmp(&left.is_primary)
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(displays)
}

pub fn enumerate_displays() -> Result<Vec<DisplayMetadata>, String> {
    let (connection, screen_num) = connect()?;
    enumerate_displays_with_connection(&connection, screen_num)
}

pub fn display_at_cursor() -> Result<DisplayMetadata, String> {
    let (connection, screen_num) = connect()?;
    let root = root_window(&connection, screen_num)?;
    let pointer = connection
        .query_pointer(root)
        .map_err(|error| format!("Could not read the X11 pointer position: {error}"))?
        .reply()
        .map_err(|error| format!("Could not read the X11 pointer position: {error}"))?;
    let displays = enumerate_displays_with_connection(&connection, screen_num)?;
    let selected = select_display_at_point(
        &displays,
        PhysicalPoint {
            x: i32::from(pointer.root_x),
            y: i32::from(pointer.root_y),
        },
    )?
    .clone();
    crate::platform::trace_event(&format!(
        "capture.cursor_display point=({}, {}) id={:?} bounds=({}, {}, {}, {}) dpi={}",
        pointer.root_x,
        pointer.root_y,
        selected.id,
        selected.bounds.left,
        selected.bounds.top,
        selected.bounds.right,
        selected.bounds.bottom,
        selected.effective_dpi
    ));
    Ok(selected)
}

pub fn capture_display(requested_id: Option<&str>) -> Result<CapturedFrame, String> {
    let (connection, screen_num) = connect()?;
    let displays = enumerate_displays_with_connection(&connection, screen_num)?;
    let selected = select_display(&displays, requested_id)?.clone();
    let root = root_window(&connection, screen_num)?;
    let screen = connection
        .setup()
        .roots
        .get(screen_num)
        .ok_or_else(|| "The X11 display reported no screen".to_string())?;
    let x = i16::try_from(selected.bounds.left)
        .map_err(|_| "Selected display X coordinate exceeds the X11 protocol range")?;
    let y = i16::try_from(selected.bounds.top)
        .map_err(|_| "Selected display Y coordinate exceeds the X11 protocol range")?;
    let width = u16::try_from(selected.bounds.width())
        .map_err(|_| "Selected display width exceeds the X11 protocol range")?;
    let height = u16::try_from(selected.bounds.height())
        .map_err(|_| "Selected display height exceeds the X11 protocol range")?;
    let reply = connection
        .get_image(ImageFormat::Z_PIXMAP, root, x, y, width, height, !0)
        .map_err(|error| format!("XGetImage failed while capturing {}: {error}", selected.id))?
        .reply()
        .map_err(|error| format!("XGetImage failed while capturing {}: {error}", selected.id))?;

    let bits_per_pixel = connection
        .setup()
        .pixmap_formats
        .iter()
        .find(|format| format.depth == reply.depth)
        .map(|format| format.bits_per_pixel)
        .unwrap_or(if reply.depth > 16 {
            32
        } else {
            reply.depth.into()
        });
    let scanline_pad = connection
        .setup()
        .pixmap_formats
        .iter()
        .find(|format| format.depth == reply.depth)
        .map(|format| format.scanline_pad)
        .unwrap_or(32);
    let visual = connection
        .setup()
        .roots
        .get(screen_num)
        .and_then(|screen| {
            screen
                .allowed_depths
                .iter()
                .flat_map(|depth| depth.visuals.iter())
                .find(|visual| visual.visual_id == screen.root_visual)
        })
        .or_else(|| {
            screen
                .allowed_depths
                .iter()
                .flat_map(|depth| depth.visuals.iter())
                .next()
        })
        .ok_or_else(|| "The X11 root window has no usable visual".to_string())?;
    let little_endian = connection.setup().image_byte_order == ImageOrder::LSB_FIRST;
    let rgba = z_pixmap_to_rgba(
        &reply.data,
        usize::from(width),
        usize::from(height),
        bits_per_pixel.into(),
        scanline_pad,
        little_endian,
        visual.red_mask,
        visual.green_mask,
        visual.blue_mask,
    )?;

    let current_displays = enumerate_displays_with_connection(&connection, screen_num)?;
    let current = current_displays
        .iter()
        .find(|display| display.id == selected.id)
        .ok_or_else(|| {
            format!(
                "Selected display '{}' disconnected during capture",
                selected.id
            )
        })?;
    if current != &selected {
        return Err(format!(
            "Selected display '{}' changed bounds or DPI during capture",
            selected.id
        ));
    }

    log::info!(
        "X11 capture completed display={} size={}x{} depth={}",
        selected.id,
        width,
        height,
        reply.depth
    );
    CapturedFrame::new(u32::from(width), u32::from(height), rgba)
        .map_err(str::to_owned)?
        .with_display_metadata(selected)
        .map_err(str::to_owned)
}

pub fn prepare_capture() -> Result<(), String> {
    Ok(())
}

fn scale_channel(value: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let maximum = mask >> shift;
    if maximum == 0 {
        return 0;
    }
    let component = (value & mask) >> shift;
    ((u64::from(component) * 255 + u64::from(maximum) / 2) / u64::from(maximum)) as u8
}

#[allow(clippy::too_many_arguments)]
fn z_pixmap_to_rgba(
    data: &[u8],
    width: usize,
    height: usize,
    bits_per_pixel: usize,
    scanline_pad: u8,
    little_endian: bool,
    red_mask: u32,
    green_mask: u32,
    blue_mask: u32,
) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("The X11 capture returned an empty image".into());
    }
    if !matches!(bits_per_pixel, 16 | 24 | 32) {
        return Err(format!(
            "Unsupported X11 root pixel format: {bits_per_pixel} bits per pixel"
        ));
    }
    let pad = usize::from(scanline_pad.max(8));
    let row_bits = width
        .checked_mul(bits_per_pixel)
        .ok_or("X11 capture row size overflow")?;
    let stride_bits = row_bits
        .checked_add(pad - 1)
        .map(|bits| (bits / pad) * pad)
        .ok_or("X11 capture stride overflow")?;
    let stride = stride_bits / 8;
    let required = stride
        .checked_mul(height)
        .ok_or("X11 capture size overflow")?;
    if data.len() < required {
        return Err(format!(
            "X11 capture returned {} bytes, expected at least {required}",
            data.len()
        ));
    }
    let bytes_per_pixel = bits_per_pixel / 8;
    let mut rgba = Vec::with_capacity(
        width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or("X11 capture pixel buffer overflow")?,
    );
    for row in 0..height {
        let row_start = row * stride;
        for column in 0..width {
            let offset = row_start + column * bytes_per_pixel;
            let pixel = match (bits_per_pixel, little_endian) {
                (32, true) => u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()),
                (32, false) => u32::from_be_bytes(data[offset..offset + 4].try_into().unwrap()),
                (24, true) => {
                    u32::from(data[offset])
                        | (u32::from(data[offset + 1]) << 8)
                        | (u32::from(data[offset + 2]) << 16)
                }
                (24, false) => {
                    (u32::from(data[offset]) << 16)
                        | (u32::from(data[offset + 1]) << 8)
                        | u32::from(data[offset + 2])
                }
                (16, true) => u32::from(u16::from_le_bytes(
                    data[offset..offset + 2].try_into().unwrap(),
                )),
                (16, false) => u32::from(u16::from_be_bytes(
                    data[offset..offset + 2].try_into().unwrap(),
                )),
                _ => unreachable!("validated bits per pixel"),
            };
            rgba.push(scale_channel(pixel, red_mask));
            rgba.push(scale_channel(pixel, green_mask));
            rgba.push(scale_channel(pixel, blue_mask));
            rgba.push(255);
        }
    }
    Ok(rgba)
}

pub(super) fn modifiers_for_hotkey(config: HotkeyConfig) -> ModMask {
    let mut modifiers = ModMask::default();
    if config.modifiers & MOD_CONTROL != 0 {
        modifiers |= ModMask::CONTROL;
    }
    if config.modifiers & MOD_SHIFT != 0 {
        modifiers |= ModMask::SHIFT;
    }
    if config.modifiers & MOD_ALT != 0 {
        modifiers |= ModMask::M1;
    }
    modifiers
}

fn keysym_for_character(character: char) -> u32 {
    let code = character as u32;
    if (0x20..=0x7e).contains(&code) || (0xa0..=0xff).contains(&code) {
        code
    } else {
        0x0100_0000 | code
    }
}

pub(super) fn keysym_for_hotkey(config: HotkeyConfig) -> Result<u32, String> {
    if config.key_character != 0 {
        let character = char::from_u32(config.key_character)
            .ok_or_else(|| "The shortcut key is not a valid Unicode character".to_string())?;
        return Ok(keysym_for_character(character));
    }
    if (b'A' as u32..=b'Z' as u32).contains(&config.virtual_key) {
        return Ok(config.virtual_key + 0x20);
    }
    if (b'0' as u32..=b'9' as u32).contains(&config.virtual_key) {
        return Ok(config.virtual_key);
    }
    let keysym = match config.virtual_key {
        0x08 => 0xff08,
        0x09 => 0xff09,
        0x0d => 0xff0d,
        0x13 => 0xff13,
        0x14 => 0xffe5,
        0x1b => 0xff1b,
        0x20 => 0x20,
        0x21 => 0xff55,
        0x22 => 0xff56,
        0x23 => 0xff57,
        0x24 => 0xff50,
        0x25 => 0xff51,
        0x26 => 0xff52,
        0x27 => 0xff53,
        0x28 => 0xff54,
        0x2c => 0xff61,
        0x2d => 0xff63,
        0x2e => 0xffff,
        0x5d => 0xff67,
        0x70..=0x87 => 0xffbe + (config.virtual_key - 0x70),
        0x91 => 0xff14,
        0xa6 => 0x1008_ff26,
        _ => {
            return Err(format!(
                "Unsupported X11 shortcut key code 0x{:X}",
                config.virtual_key
            ))
        }
    };
    Ok(keysym)
}

pub(super) fn keycode_for_keysym(
    connection: &RustConnection,
    keysym: u32,
) -> Result<Keycode, String> {
    let setup = connection.setup();
    let first = setup.min_keycode;
    let count = setup
        .max_keycode
        .checked_sub(first)
        .and_then(|difference| difference.checked_add(1))
        .ok_or_else(|| "The X11 keyboard mapping range is invalid".to_string())?;
    let mapping = connection
        .get_keyboard_mapping(first, count)
        .map_err(|error| format!("Could not read the X11 keyboard mapping: {error}"))?
        .reply()
        .map_err(|error| format!("Could not read the X11 keyboard mapping: {error}"))?;
    let per_keycode = usize::from(mapping.keysyms_per_keycode);
    if per_keycode == 0 {
        return Err("The X11 keyboard mapping is empty".into());
    }
    for (index, candidate) in mapping.keysyms.chunks_exact(per_keycode).enumerate() {
        if candidate.contains(&keysym) {
            let keycode = u32::from(first)
                .checked_add(index as u32)
                .and_then(|value| u8::try_from(value).ok())
                .ok_or_else(|| "The X11 keycode exceeds the protocol range".to_string())?;
            return Ok(keycode);
        }
    }
    Err(format!(
        "The current X11 keyboard layout does not contain keysym 0x{keysym:X}"
    ))
}

pub(super) fn grab_modifier_variants(modifiers: ModMask) -> [ModMask; 4] {
    [
        modifiers,
        modifiers | ModMask::LOCK,
        modifiers | ModMask::M2,
        modifiers | ModMask::LOCK | ModMask::M2,
    ]
}

pub(super) fn grab_shortcut(
    connection: &RustConnection,
    root: Window,
    config: HotkeyConfig,
) -> Result<Vec<(Keycode, ModMask)>, String> {
    let keysym = keysym_for_hotkey(config)?;
    let keycode = keycode_for_keysym(connection, keysym)?;
    let modifiers = modifiers_for_hotkey(config);
    let mut grabbed = Vec::with_capacity(4);
    for variant in grab_modifier_variants(modifiers) {
        let grab_result = connection
            .grab_key(
                false,
                root,
                variant,
                keycode,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
            )
            .map_err(|error| error.to_string())
            .and_then(|cookie| cookie.check().map_err(|error| error.to_string()));
        if let Err(error) = grab_result {
            for (grabbed_keycode, grabbed_modifiers) in grabbed {
                if let Ok(cookie) = connection.ungrab_key(grabbed_keycode, root, grabbed_modifiers)
                {
                    cookie.ignore_error();
                }
            }
            return Err(format!(
                "{} is already registered by another X11 application or rejected by the X11 server ({error})",
                config.display()
            ));
        }
        grabbed.push((keycode, variant));
    }
    Ok(grabbed)
}

pub(super) fn ungrab_shortcut(
    connection: &RustConnection,
    root: Window,
    grabbed: &[(Keycode, ModMask)],
) {
    for (keycode, modifiers) in grabbed {
        if let Err(error) = connection.ungrab_key(*keycode, root, *modifiers) {
            log::warn!("Could not release the X11 shortcut grab: {error}");
        }
    }
    let _ = connection.flush();
}

#[cfg(test)]
mod tests {
    use super::{parse_xft_dpi, scale_channel, z_pixmap_to_rgba};

    #[test]
    fn parses_xft_dpi_resource_manager_values() {
        assert_eq!(parse_xft_dpi("Xft.dpi:\t144\n"), Some(144));
        assert_eq!(
            parse_xft_dpi("Xft.antialias: 1\nXft.dpi: 120.4\n"),
            Some(120)
        );
        assert_eq!(parse_xft_dpi("Xft.dpi: not-a-number"), None);
        assert_eq!(parse_xft_dpi("Xft.dpi: 9000"), None);
    }

    #[test]
    fn converts_typical_32bit_bgrx_x11_pixels_to_opaque_rgba() {
        let data = [0x30, 0x20, 0x10, 0xff, 0x00, 0xff, 0x00, 0x00];
        let rgba = z_pixmap_to_rgba(
            &data,
            2,
            1,
            32,
            32,
            true,
            0x00ff_0000,
            0x0000_ff00,
            0x0000_00ff,
        )
        .unwrap();
        assert_eq!(rgba, vec![0x10, 0x20, 0x30, 255, 0x00, 0xff, 0x00, 255]);
    }

    #[test]
    fn converts_padded_24bit_pixels_and_big_endian_order() {
        let data = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x00, 0x00];
        let little = z_pixmap_to_rgba(
            &data,
            2,
            1,
            24,
            32,
            true,
            0x00ff_0000,
            0x0000_ff00,
            0x0000_00ff,
        )
        .unwrap();
        assert_eq!(little, vec![0x30, 0x20, 0x10, 255, 0x60, 0x50, 0x40, 255]);
        let big = z_pixmap_to_rgba(
            &[0x10, 0x20, 0x30, 0x00],
            1,
            1,
            24,
            32,
            false,
            0x00ff_0000,
            0x0000_ff00,
            0x0000_00ff,
        )
        .unwrap();
        assert_eq!(big, vec![0x10, 0x20, 0x30, 255]);
    }

    #[test]
    fn scales_ten_bit_channels_to_eight_bit_opacity() {
        assert_eq!(scale_channel(0x3ff, 0x3ff), 255);
        assert_eq!(scale_channel(0, 0x3ff), 0);
        assert_eq!(scale_channel(0x200, 0x3ff), 128);
    }

    #[test]
    fn captures_the_primary_display_when_x11_is_available() {
        if std::env::var_os("DISPLAY").is_none() {
            return;
        }
        let displays = super::enumerate_displays().expect("enumerate X11 displays");
        assert!(!displays.is_empty());
        let primary = displays
            .iter()
            .find(|display| display.is_primary)
            .unwrap_or(&displays[0]);
        let frame = super::capture_display(None).expect("capture primary X11 display");
        assert_eq!(frame.width(), primary.bounds.width());
        assert_eq!(frame.height(), primary.bounds.height());
        assert_eq!(
            frame.pixels().len(),
            (frame.width() * frame.height() * 4) as usize
        );
        assert!(frame.pixels().chunks_exact(4).all(|pixel| pixel[3] == 255));
    }
}
