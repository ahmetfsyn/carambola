//! Linux desktop integration for X11 and Wayland sessions.

mod hotkey;
mod wayland;
mod x11;

use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions, TryLockError},
    path::PathBuf,
    sync::{
        mpsc::{self, Sender},
        Mutex, OnceLock,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub use hotkey::ShortcutService;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionKind {
    X11,
    Wayland,
}

/// Prefer the Wayland portal whenever a Wayland compositor is present, even
/// if XWayland also exported a DISPLAY variable.
pub fn session_kind() -> Result<SessionKind, String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty()) {
        return Ok(SessionKind::Wayland);
    }
    if std::env::var_os("DISPLAY").is_some_and(|value| !value.is_empty()) {
        return Ok(SessionKind::X11);
    }
    Err(
        "No graphical session detected. Start Carambola inside an X11 or Wayland desktop session."
            .into(),
    )
}

pub fn initialize() -> Result<(), String> {
    session_kind().map(|_| ())
}

pub fn enumerate_displays() -> Result<Vec<crate::core::display::DisplayMetadata>, String> {
    match session_kind()? {
        SessionKind::X11 => x11::enumerate_displays(),
        SessionKind::Wayland => Ok(Vec::new()),
    }
}

pub fn display_at_cursor_id() -> Result<Option<String>, String> {
    match session_kind()? {
        SessionKind::X11 => x11::display_at_cursor().map(|display| Some(display.id)),
        SessionKind::Wayland => Ok(None),
    }
}

pub fn capture_display(
    requested_id: Option<&str>,
) -> Result<crate::core::frame::CapturedFrame, String> {
    match session_kind()? {
        SessionKind::X11 => x11::capture_display(requested_id),
        SessionKind::Wayland => {
            if requested_id.is_some() {
                return Err(
                    "The Wayland desktop portal chooses the captured monitor; direct monitor selection is unavailable"
                        .into(),
                );
            }
            wayland::capture_screenshot()
        }
    }
}

pub fn prepare_capture() -> Result<(), String> {
    match session_kind()? {
        SessionKind::X11 => x11::prepare_capture(),
        SessionKind::Wayland => Ok(()),
    }
}

pub fn activate_overlay() -> Result<(), String> {
    Ok(())
}

pub struct SingleInstanceGuard {
    _file: File,
}

impl SingleInstanceGuard {
    pub fn acquire() -> Result<Option<Self>, String> {
        let path = runtime_directory().join("carambola-instance.lock");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
        }
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(&path)
            .map_err(|error| {
                format!(
                    "Could not open the single-instance lock {}: {error}",
                    path.display()
                )
            })?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(format!(
                "Could not lock the single-instance file {}: {error}",
                path.display()
            )),
        }
    }
}

fn runtime_directory() -> PathBuf {
    if let Some(path) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) {
        if !path.as_os_str().is_empty() {
            return path;
        }
    }
    if let Some(path) = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from) {
        if !path.as_os_str().is_empty() {
            return path.join("carambola");
        }
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join(".cache").join("carambola"))
        .unwrap_or_else(|| std::env::temp_dir().join("carambola"))
}

/// StatusNotifierItem watchers are offered by KDE Plasma directly, by
/// AppIndicator extensions on GNOME, and by status-notifier plugins on XFCE.
/// Without a watcher the Slint tray would create an invisible D-Bus item.
pub fn tray_watcher_available() -> bool {
    let connection = match zbus::blocking::Connection::session() {
        Ok(connection) => connection,
        Err(error) => {
            log::warn!("Could not inspect the session bus for a system tray watcher: {error}");
            return false;
        }
    };
    let dbus = match zbus::blocking::fdo::DBusProxy::new(&connection) {
        Ok(proxy) => proxy,
        Err(error) => {
            log::warn!("Could not query the session bus for a system tray watcher: {error}");
            return false;
        }
    };
    for name in [
        "org.kde.StatusNotifierWatcher",
        "org.freedesktop.StatusNotifierWatcher",
    ] {
        match dbus.name_has_owner(name.try_into().expect("valid D-Bus name")) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(error) => log::warn!("Could not check for {name}: {error}"),
        }
    }
    false
}

enum ClipboardCommand {
    SetImage {
        width: usize,
        height: usize,
        pixels: Vec<u8>,
        reply: mpsc::SyncSender<Result<(), String>>,
    },
    SetText {
        text: String,
        reply: mpsc::SyncSender<Result<(), String>>,
    },
    Shutdown,
}

struct ClipboardWorker {
    sender: Sender<ClipboardCommand>,
    join: JoinHandle<()>,
}

static CLIPBOARD_WORKER: OnceLock<Mutex<Option<ClipboardWorker>>> = OnceLock::new();

fn clipboard_sender() -> Result<Sender<ClipboardCommand>, String> {
    let slot = CLIPBOARD_WORKER.get_or_init(|| Mutex::new(None));
    let mut guard = slot
        .lock()
        .map_err(|_| "The clipboard worker lock is unavailable".to_string())?;
    if guard.is_none() {
        let (sender, receiver) = mpsc::channel::<ClipboardCommand>();
        let join = thread::Builder::new()
            .name("carambola-linux-clipboard".into())
            .spawn(move || clipboard_worker(receiver))
            .map_err(|error| format!("Could not start the Linux clipboard worker: {error}"))?;
        *guard = Some(ClipboardWorker {
            sender: sender.clone(),
            join,
        });
    }
    guard
        .as_ref()
        .map(|worker| worker.sender.clone())
        .ok_or_else(|| "The Linux clipboard worker is unavailable".to_string())
}

fn clipboard_worker(receiver: mpsc::Receiver<ClipboardCommand>) {
    let mut clipboard: Option<arboard::Clipboard> = None;
    while let Ok(command) = receiver.recv() {
        match command {
            ClipboardCommand::SetImage {
                width,
                height,
                pixels,
                reply,
            } => {
                let result = ensure_clipboard(&mut clipboard).and_then(|clipboard| {
                    clipboard
                        .set_image(arboard::ImageData {
                            width,
                            height,
                            bytes: std::borrow::Cow::Owned(pixels),
                        })
                        .map_err(|error| format!("Could not copy the screenshot image: {error}"))
                });
                let _ = reply.send(result);
            }
            ClipboardCommand::SetText { text, reply } => {
                let result = ensure_clipboard(&mut clipboard).and_then(|clipboard| {
                    clipboard
                        .set_text(text)
                        .map_err(|error| format!("Could not copy recognized text: {error}"))
                });
                let _ = reply.send(result);
            }
            ClipboardCommand::Shutdown => break,
        }
    }
    drop(clipboard);
}

fn ensure_clipboard(
    slot: &mut Option<arboard::Clipboard>,
) -> Result<&mut arboard::Clipboard, String> {
    if slot.is_none() {
        let clipboard = arboard::Clipboard::new().map_err(|error| {
            format!(
                "Could not open the Linux clipboard. On Wayland the compositor must support wlr-data-control: {error}"
            )
        })?;
        *slot = Some(clipboard);
    }
    slot.as_mut()
        .ok_or_else(|| "The Linux clipboard is unavailable".to_string())
}

pub fn copy_image_to_clipboard(frame: &crate::core::frame::CapturedFrame) -> Result<(), String> {
    let sender = clipboard_sender()?;
    let (reply, result) = mpsc::sync_channel(1);
    sender
        .send(ClipboardCommand::SetImage {
            width: frame.width() as usize,
            height: frame.height() as usize,
            pixels: frame.pixels().to_vec(),
            reply,
        })
        .map_err(|_| "The Linux clipboard worker has stopped".to_string())?;
    result
        .recv()
        .map_err(|_| "The Linux clipboard worker stopped before replying".to_string())?
}

pub fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    let sender = clipboard_sender()?;
    let (reply, result) = mpsc::sync_channel(1);
    sender
        .send(ClipboardCommand::SetText {
            text: text.to_owned(),
            reply,
        })
        .map_err(|_| "The Linux clipboard worker has stopped".to_string())?;
    result
        .recv()
        .map_err(|_| "The Linux clipboard worker stopped before replying".to_string())?
}

enum NotificationCommand {
    Show(String),
    Shutdown,
}

struct NotificationWorker {
    sender: Sender<NotificationCommand>,
    join: JoinHandle<()>,
}

static NOTIFICATION_WORKER: OnceLock<Mutex<Option<NotificationWorker>>> = OnceLock::new();

fn notification_sender() -> Result<Sender<NotificationCommand>, String> {
    let slot = NOTIFICATION_WORKER.get_or_init(|| Mutex::new(None));
    let mut guard = slot
        .lock()
        .map_err(|_| "The notification worker lock is unavailable".to_string())?;
    if guard.is_none() {
        let (sender, receiver) = mpsc::channel::<NotificationCommand>();
        let join = thread::Builder::new()
            .name("carambola-linux-notifications".into())
            .spawn(move || notification_worker(receiver))
            .map_err(|error| format!("Could not start the Linux notification worker: {error}"))?;
        *guard = Some(NotificationWorker {
            sender: sender.clone(),
            join,
        });
    }
    guard
        .as_ref()
        .map(|worker| worker.sender.clone())
        .ok_or_else(|| "The Linux notification worker is unavailable".to_string())
}

fn notification_worker(receiver: mpsc::Receiver<NotificationCommand>) {
    while let Ok(command) = receiver.recv() {
        match command {
            NotificationCommand::Show(message) => {
                if let Err(error) = show_notification_now(&message) {
                    log::warn!("Could not show desktop notification: {error}");
                }
            }
            NotificationCommand::Shutdown => break,
        }
    }
}

fn show_notification_now(message: &str) -> Result<(), String> {
    let connection = zbus::blocking::connection::Builder::session()
        .map_err(|error| format!("Could not connect to the desktop session bus: {error}"))?
        .method_timeout(Duration::from_secs(3))
        .build()
        .map_err(|error| format!("Could not connect to the desktop session bus: {error}"))?;
    let proxy = zbus::blocking::Proxy::new(
        &connection,
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
    )
    .map_err(|error| format!("Could not open the desktop notification service: {error}"))?;
    let mut hints = HashMap::new();
    hints.insert(
        "desktop-entry",
        zbus::zvariant::Value::from("io.carambola.Carambola"),
    );
    let notification_id: u32 = proxy
        .call(
            "Notify",
            &(
                "Carambola",
                0u32,
                "io.carambola.Carambola",
                "Carambola",
                message,
                Vec::<&str>::new(),
                hints,
                5000i32,
            ),
        )
        .map_err(|error| format!("The desktop notification service is unavailable: {error}"))?;
    if notification_id == 0 {
        log::debug!("The notification service did not return an identifier");
    }
    Ok(())
}

/// Notifications are delivered on a background thread so an unavailable or
/// slow desktop notification service never blocks the UI.
pub fn show_notification(message: &str) -> Result<(), String> {
    notification_sender()?
        .send(NotificationCommand::Show(message.to_owned()))
        .map_err(|_| "The Linux notification worker has stopped".to_string())
}

pub fn shutdown() {
    if let Some(slot) = NOTIFICATION_WORKER.get() {
        let worker = slot.lock().ok().and_then(|mut guard| guard.take());
        if let Some(worker) = worker {
            let _ = worker.sender.send(NotificationCommand::Shutdown);
            if worker.join.join().is_err() {
                log::warn!("The Linux notification worker panicked during shutdown");
            }
        }
    }
    let Some(slot) = CLIPBOARD_WORKER.get() else {
        return;
    };
    let worker = slot.lock().ok().and_then(|mut guard| guard.take());
    if let Some(worker) = worker {
        let _ = worker.sender.send(ClipboardCommand::Shutdown);
        if worker.join.join().is_err() {
            log::warn!("The Linux clipboard worker panicked during shutdown");
        }
    }
}
