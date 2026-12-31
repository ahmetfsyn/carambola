//! XDG Desktop Portal screenshot capture and Wayland shortcut helpers.

use crate::core::{
    frame::CapturedFrame,
    hotkey::{HotkeyConfig, MOD_ALT, MOD_CONTROL, MOD_SHIFT},
};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

pub(super) const PORTAL_BUS: &str = "org.freedesktop.portal.Desktop";
pub(super) const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
pub(super) const REQUEST_INTERFACE: &str = "org.freedesktop.portal.Request";
pub(super) const GLOBAL_SHORTCUTS_INTERFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
const SCREENSHOT_INTERFACE: &str = "org.freedesktop.portal.Screenshot";

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

pub(super) fn next_token(prefix: &str) -> String {
    let id = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
    format!("carambola_{prefix}_{}_{id}", std::process::id())
}

fn sender_token(connection: &Connection) -> Result<String, String> {
    let unique = connection
        .unique_name()
        .ok_or_else(|| "The session bus did not assign a unique name".to_string())?;
    Ok(unique.as_str().trim_start_matches(':').replace('.', "_"))
}

pub(super) fn request_path(connection: &Connection, token: &str) -> Result<String, String> {
    let sender = sender_token(connection)?;
    Ok(format!(
        "/org/freedesktop/portal/desktop/request/{sender}/{token}"
    ))
}

type PortalResults = HashMap<String, OwnedValue>;

fn wait_for_response(
    connection: &Connection,
    proxy: &Proxy<'_>,
    expected_path: &str,
    method: &str,
    body: &(impl serde::Serialize + zbus::zvariant::DynamicType),
) -> Result<PortalResults, String> {
    let expected_proxy = Proxy::new(connection, PORTAL_BUS, expected_path, REQUEST_INTERFACE)
        .map_err(|error| format!("Could not prepare the portal request listener: {error}"))?;
    let mut expected_signals = expected_proxy
        .receive_signal("Response")
        .map_err(|error| format!("Could not listen for the portal response: {error}"))?;
    let returned_path: OwnedObjectPath = proxy
        .call(method, body)
        .map_err(|error| format_portal_error(method, error))?;
    let returned = returned_path.as_str();
    let mut fallback_proxy = None;
    let mut fallback_signals = None;
    if returned != expected_path {
        let proxy = Proxy::new(connection, PORTAL_BUS, returned, REQUEST_INTERFACE)
            .map_err(|error| format!("Could not open the portal request object: {error}"))?;
        fallback_signals = Some(
            proxy
                .receive_signal("Response")
                .map_err(|error| format!("Could not listen for the portal response: {error}"))?,
        );
        fallback_proxy = Some(proxy);
    }
    let message = match fallback_signals.as_mut() {
        Some(signals) => signals
            .next()
            .or_else(|| expected_signals.next())
            .ok_or_else(|| {
                format!("The desktop portal closed the {method} request unexpectedly")
            })?,
        None => expected_signals.next().ok_or_else(|| {
            format!("The desktop portal closed the {method} request unexpectedly")
        })?,
    };
    drop(fallback_proxy);
    let (response, results): (u32, PortalResults) = message
        .body()
        .deserialize()
        .map_err(|error| format!("Could not decode the portal {method} response: {error}"))?;
    match response {
        0 => Ok(results),
        1 => Err(format!("The {method} request was cancelled")),
        code => Err(format!(
            "The desktop portal rejected {method} (response {code})"
        )),
    }
}

pub(super) fn format_portal_error(method: &str, error: zbus::Error) -> String {
    let text = error.to_string();
    if text.contains("UnknownMethod")
        || text.contains("UnknownInterface")
        || text.contains("ServiceUnknown")
        || text.contains("UnknownObject")
    {
        format!(
            "The desktop portal does not implement {method}. Install xdg-desktop-portal and a compositor backend that supports this interface."
        )
    } else {
        format!("The desktop portal {method} call failed: {error}")
    }
}

pub fn capture_screenshot() -> Result<CapturedFrame, String> {
    let connection = Connection::session()
        .map_err(|error| format!("Could not connect to the desktop session bus: {error}"))?;
    let portal = Proxy::new(&connection, PORTAL_BUS, PORTAL_PATH, SCREENSHOT_INTERFACE)
        .map_err(|error| format!("Could not open the Screenshot portal: {error}"))?;
    let token = next_token("screenshot");
    let path = request_path(&connection, &token)?;
    let mut options = HashMap::new();
    options.insert("handle_token", Value::from(token.as_str()));
    // Ask the compositor to show its own consent and target selection UI.
    options.insert("interactive", Value::from(true));
    options.insert("modal", Value::from(false));
    let results = wait_for_response(&connection, &portal, &path, "Screenshot", &("", options))?;
    let uri = results
        .get("uri")
        .ok_or_else(|| "The Screenshot portal returned no screenshot URI".to_string())
        .and_then(|value| {
            let cloned = value.try_clone().map_err(|error| {
                format!("The Screenshot portal returned an invalid URI: {error}")
            })?;
            String::try_from(cloned)
                .map_err(|error| format!("The Screenshot portal returned an invalid URI: {error}"))
        })?;
    let path = file_uri_to_path(&uri)?;
    let bytes = fs::read(&path).map_err(|error| {
        format!(
            "Could not read the portal screenshot {}: {error}",
            path.display()
        )
    })?;
    if let Err(error) = fs::remove_file(&path) {
        log::debug!(
            "Could not remove portal screenshot file {} after reading it: {error}",
            path.display()
        );
    }
    let image = image::load_from_memory(&bytes)
        .map_err(|error| format!("Could not decode the portal screenshot: {error}"))?;
    let width = image.width();
    let height = image.height();
    let mut rgba = image.into_rgba8().into_raw();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    log::info!("Wayland portal screenshot captured size={width}x{height}");
    CapturedFrame::new(width, height, rgba).map_err(str::to_owned)
}

fn percent_decode(input: &str) -> Result<Vec<u8>, String> {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err("The portal screenshot URI has a truncated escape sequence".into());
            }
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).map_err(|_| {
                "The portal screenshot URI has an invalid escape sequence".to_string()
            })?;
            let value = u8::from_str_radix(hex, 16).map_err(|_| {
                "The portal screenshot URI has an invalid escape sequence".to_string()
            })?;
            output.push(value);
            index += 3;
        } else {
            output.push(bytes[index]);
            index += 1;
        }
    }
    Ok(output)
}

fn file_uri_to_path(uri: &str) -> Result<PathBuf, String> {
    use std::os::unix::ffi::OsStringExt;
    let rest = uri
        .strip_prefix("file://")
        .ok_or_else(|| format!("The portal returned an unsupported screenshot URI: {uri}"))?;
    let encoded_path = if rest.starts_with('/') {
        rest.to_string()
    } else {
        let (host, path) = rest
            .split_once('/')
            .ok_or_else(|| format!("The portal returned an invalid file URI: {uri}"))?;
        if !host.is_empty() && host != "localhost" {
            return Err(format!(
                "The portal returned a screenshot on a remote host, which is unsupported: {uri}"
            ));
        }
        format!("/{path}")
    };
    let decoded = percent_decode(&encoded_path)?;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(decoded)))
}

fn key_name_for_virtual_key(virtual_key: u32) -> Option<String> {
    if (b'A' as u32..=b'Z' as u32).contains(&virtual_key) {
        return Some((virtual_key as u8 as char).to_ascii_lowercase().to_string());
    }
    if (b'0' as u32..=b'9' as u32).contains(&virtual_key) {
        return Some((virtual_key as u8 as char).to_string());
    }
    Some(match virtual_key {
        0x08 => "BackSpace".into(),
        0x09 => "Tab".into(),
        0x0d => "Return".into(),
        0x13 => "Pause".into(),
        0x14 => "Caps_Lock".into(),
        0x1b => "Escape".into(),
        0x20 => "space".into(),
        0x21 => "Prior".into(),
        0x22 => "Next".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0x2c => "Print".into(),
        0x2d => "Insert".into(),
        0x2e => "Delete".into(),
        0x5d => "Menu".into(),
        0x70..=0x87 => format!("F{}", virtual_key - 0x70 + 1),
        0x91 => "Scroll_Lock".into(),
        0xa6 => "Back".into(),
        _ => return None,
    })
}

fn key_name_for_character(character: char) -> Option<String> {
    if character.is_ascii_alphanumeric() {
        return Some(character.to_ascii_lowercase().to_string());
    }
    let name = match character {
        ' ' => "space",
        '"' => "quotedbl",
        '\'' => "apostrophe",
        ';' => "semicolon",
        ',' => "comma",
        '.' => "period",
        '/' => "slash",
        '\\' => "backslash",
        '-' => "minus",
        '=' => "equal",
        '[' => "bracketleft",
        ']' => "bracketright",
        '`' => "grave",
        '!' => "exclam",
        '@' => "at",
        '#' => "numbersign",
        '$' => "dollar",
        '%' => "percent",
        '^' => "asciicircum",
        '&' => "ampersand",
        '*' => "asterisk",
        '(' => "parenleft",
        ')' => "parenright",
        '_' => "underscore",
        '+' => "plus",
        '{' => "braceleft",
        '}' => "braceright",
        '|' => "bar",
        ':' => "colon",
        '<' => "less",
        '>' => "greater",
        '?' => "question",
        '~' => "asciitilde",
        _ => return None,
    };
    Some(name.into())
}

/// Convert a shortcut into the XDG shortcuts specification trigger syntax.
pub fn preferred_trigger(config: HotkeyConfig) -> Option<String> {
    let key = if config.key_character != 0 {
        key_name_for_character(char::from_u32(config.key_character)?)?
    } else {
        key_name_for_virtual_key(config.virtual_key)?
    };
    let mut trigger = String::new();
    if config.modifiers & MOD_CONTROL != 0 {
        trigger.push_str("CTRL+");
    }
    if config.modifiers & MOD_ALT != 0 {
        trigger.push_str("ALT+");
    }
    if config.modifiers & MOD_SHIFT != 0 {
        trigger.push_str("SHIFT+");
    }
    trigger.push_str(&key);
    Some(trigger)
}

#[cfg(test)]
mod tests {
    use super::{file_uri_to_path, percent_decode, preferred_trigger};
    use crate::core::hotkey::HotkeyConfig;

    #[test]
    fn decodes_percent_escaped_portal_file_uris() {
        let path = file_uri_to_path("file:///tmp/Carambola%20shot.png").unwrap();
        assert_eq!(path.to_string_lossy(), "/tmp/Carambola shot.png");
        let localhost = file_uri_to_path("file://localhost/tmp/shot.png").unwrap();
        assert_eq!(localhost.to_string_lossy(), "/tmp/shot.png");
        assert!(file_uri_to_path("https://example.com/shot.png").is_err());
        assert!(file_uri_to_path("file://remote/tmp/shot.png").is_err());
        assert!(percent_decode("bad%2").is_err());
    }

    #[test]
    fn formats_xdg_shortcut_triggers() {
        assert_eq!(
            preferred_trigger(HotkeyConfig::DEFAULT).as_deref(),
            Some("CTRL+SHIFT+s")
        );
        let function_key = HotkeyConfig {
            modifiers: crate::core::hotkey::MOD_ALT,
            virtual_key: 0x72,
            key_character: 0,
        };
        assert_eq!(preferred_trigger(function_key).as_deref(), Some("ALT+F3"));
        let quoted = HotkeyConfig {
            modifiers: crate::core::hotkey::MOD_ALT,
            virtual_key: 0,
            key_character: '"' as u32,
        };
        assert_eq!(preferred_trigger(quoted).as_deref(), Some("ALT+quotedbl"));
    }
}
