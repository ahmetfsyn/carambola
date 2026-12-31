//! Screenshot toast notifications for unpackaged Windows desktop builds.

use std::{
    collections::HashMap,
    ffi::c_void,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc, Mutex, OnceLock,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::core::{
    frame::CapturedFrame,
    notification_preview::{sweep_stale_preview_files, TempPreviewFile},
};
use windows::{
    core::{IInspectable, Interface, GUID, HSTRING, PCWSTR, PWSTR},
    Data::Xml::Dom::XmlDocument,
    Foundation::TypedEventHandler,
    Win32::{
        Foundation::PROPERTYKEY,
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemAlloc, CoTaskMemFree, CoUninitialize,
                IPersistFile,
                StructuredStorage::{PropVariantClear, PROPVARIANT},
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
            },
            Variant::VT_LPWSTR,
            WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
        },
        UI::Shell::PropertiesSystem::IPropertyStore,
        UI::Shell::{
            FOLDERID_Programs, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
        },
    },
    UI::Notifications::{
        NotificationSetting, ToastDismissedEventArgs, ToastFailedEventArgs, ToastNotification,
        ToastNotificationManager,
    },
};

const APP_USER_MODEL_ID: &str = "io.carambola.desktop";
static NEXT_NOTIFICATION_ID: AtomicU64 = AtomicU64::new(0);
static NOTIFICATION_WORKER: OnceLock<Mutex<Option<NotificationWorker>>> = OnceLock::new();

struct PendingNotification {
    // Keep the WinRT event source alive so Dismissed/Failed can release the
    // image only after Explorer has finished using the toast.
    _toast: ToastNotification,
    _preview: TempPreviewFile,
}

type PendingMap = Arc<Mutex<HashMap<u64, PendingNotification>>>;

const APP_USER_MODEL_ID_KEY: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

/// One long-lived MTA apartment owns every WinRT notification object for the
/// process lifetime. Per-notification `RoInitialize`/`RoUninitialize` pairs
/// would tear down the apartment while `ToastNotification` proxies and event
/// handlers kept in pending storage were still alive.
struct ComApartment;

impl ComApartment {
    fn initialize() -> windows::core::Result<Self> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
        Ok(Self)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

enum NotificationCommand {
    Show {
        message: String,
        screenshot: CapturedFrame,
        reply: mpsc::SyncSender<Result<(), String>>,
    },
    HistoryCount {
        reply: mpsc::SyncSender<Result<u32, String>>,
    },
    Shutdown {
        reply: mpsc::SyncSender<()>,
    },
}

struct NotificationWorker {
    sender: mpsc::Sender<NotificationCommand>,
    join: Option<JoinHandle<()>>,
}

fn worker_slot() -> &'static Mutex<Option<NotificationWorker>> {
    NOTIFICATION_WORKER.get_or_init(|| Mutex::new(None))
}

fn ensure_worker() -> Result<mpsc::Sender<NotificationCommand>, String> {
    let mut slot = worker_slot()
        .lock()
        .map_err(|_| "Notification worker state is unavailable".to_owned())?;
    if let Some(worker) = slot.as_ref() {
        return Ok(worker.sender.clone());
    }
    let (sender, receiver) = mpsc::channel();
    let (ready_sender, ready_receiver) = mpsc::sync_channel(1);
    let join = thread::Builder::new()
        .name("carambola-notifications".into())
        .spawn(move || run_notification_worker(receiver, ready_sender))
        .map_err(|error| format!("Could not start the notification worker: {error}"))?;
    match ready_receiver.recv() {
        Ok(Ok(())) => {
            *slot = Some(NotificationWorker {
                sender: sender.clone(),
                join: Some(join),
            });
            Ok(sender)
        }
        Ok(Err(error)) => {
            let _ = join.join();
            Err(error)
        }
        Err(error) => {
            let _ = join.join();
            Err(format!("Notification worker ended during startup: {error}"))
        }
    }
}

fn run_notification_worker(
    receiver: mpsc::Receiver<NotificationCommand>,
    ready: mpsc::SyncSender<Result<(), String>>,
) {
    let com = match ComApartment::initialize() {
        Ok(com) => com,
        Err(error) => {
            record_notification_diagnostic(
                "startup_com_initialize",
                "failed",
                Some(error.code().0),
            );
            let _ = ready.send(Err(format!("Toast COM initialization failed: {error}")));
            return;
        }
    };
    record_notification_diagnostic("startup_com_initialize", "succeeded", None);
    if let Err(error) = ensure_start_menu_shortcut() {
        record_notification_diagnostic("startup_shortcut_registration", "failed", None);
        let _ = ready.send(Err(format!("Toast shortcut registration failed: {error}")));
        return;
    }
    record_notification_diagnostic("startup_shortcut_registration", "succeeded", None);
    if let Err(error) = sweep_stale_preview_files() {
        log::warn!("Could not sweep stale notification previews: {error}");
    }
    if ready.send(Ok(())).is_err() {
        return;
    }
    super::trace_event("toast.worker.started");

    let pending: PendingMap = Arc::new(Mutex::new(HashMap::new()));
    while let Ok(command) = receiver.recv() {
        match command {
            NotificationCommand::Show {
                message,
                screenshot,
                reply,
            } => {
                let result = show_screenshot_notification_inner(&message, &screenshot, &pending);
                let _ = reply.send(result);
            }
            NotificationCommand::HistoryCount { reply } => {
                let _ = reply.send(notification_center_entry_count_inner());
            }
            NotificationCommand::Shutdown { reply } => {
                // Drop every pending toast and preview while this thread's MTA
                // is still initialized, then report completion.
                if let Ok(mut pending) = pending.lock() {
                    pending.clear();
                }
                let _ = reply.send(());
                break;
            }
        }
    }
    if let Ok(mut pending) = pending.lock() {
        pending.clear();
    }
    drop(com);
    super::trace_event("toast.worker.exit");
}

pub fn initialize_notification_registration() -> Result<(), String> {
    match ensure_worker() {
        Ok(_) => {
            record_notification_diagnostic("startup_worker", "ready", None);
            Ok(())
        }
        Err(error) => {
            record_notification_diagnostic("startup_worker", "failed", None);
            Err(error)
        }
    }
}

pub fn shutdown_notification_worker() {
    let worker = match worker_slot().lock() {
        Ok(mut slot) => slot.take(),
        Err(_) => None,
    };
    let Some(mut worker) = worker else {
        return;
    };
    let (reply, response) = mpsc::sync_channel(1);
    let sent = worker
        .sender
        .send(NotificationCommand::Shutdown { reply })
        .is_ok();
    let acknowledged = sent && response.recv_timeout(Duration::from_secs(2)).is_ok();
    if acknowledged {
        if let Some(join) = worker.join.take() {
            if join.join().is_err() {
                log::error!("Notification worker panicked during shutdown");
            }
        }
    } else {
        log::warn!("Notification worker did not acknowledge shutdown");
    }
}

pub fn notification_center_entry_count() -> Result<u32, String> {
    let sender = ensure_worker()?;
    let (reply, response) = mpsc::sync_channel(1);
    sender
        .send(NotificationCommand::HistoryCount { reply })
        .map_err(|_| "Notification worker is unavailable".to_owned())?;
    response
        .recv()
        .map_err(|_| "Notification worker stopped before answering".to_owned())?
}

fn notification_center_entry_count_inner() -> Result<u32, String> {
    let history = ToastNotificationManager::History().map_err(|error| {
        record_notification_diagnostic("notification_history", "read_failed", Some(error.code().0));
        format_windows_error(error)
    })?;
    let entries = history
        .GetHistoryWithId(&HSTRING::from(APP_USER_MODEL_ID))
        .map_err(|error| {
            record_notification_diagnostic(
                "notification_history",
                "read_failed",
                Some(error.code().0),
            );
            format_windows_error(error)
        })?;
    let count = entries.Size().map_err(format_windows_error)?;
    record_notification_diagnostic(
        "notification_history",
        if count > 0 { "entry_found" } else { "empty" },
        None,
    );
    Ok(count)
}

pub fn show_screenshot_notification(
    message: &str,
    _owner_hwnd: isize,
    screenshot: &CapturedFrame,
) -> Result<(), String> {
    super::trace_event("toast.begin");
    let result = (|| {
        let sender = ensure_worker()?;
        let (reply, response) = mpsc::sync_channel(1);
        sender
            .send(NotificationCommand::Show {
                message: message.to_owned(),
                screenshot: screenshot.clone(),
                reply,
            })
            .map_err(|_| "Notification worker is unavailable".to_owned())?;
        response
            .recv()
            .map_err(|_| "Notification worker stopped before answering".to_owned())?
    })();
    match &result {
        Ok(()) => super::trace_event("toast.submitted"),
        Err(_) => super::trace_event("toast.failed"),
    }
    result
}

fn show_screenshot_notification_inner(
    message: &str,
    screenshot: &CapturedFrame,
    pending: &PendingMap,
) -> Result<(), String> {
    record_notification_diagnostic("com_initialize", "succeeded", None);
    record_notification_diagnostic("shortcut_registration", "succeeded", None);
    super::trace_event("toast.registration.complete");

    let preview = TempPreviewFile::create(screenshot).map_err(|error| {
        record_notification_diagnostic("preview_creation", "failed", None);
        format!("Toast preview creation failed: {error}")
    })?;
    record_notification_diagnostic("preview_creation", "succeeded", None);
    super::trace_event("toast.preview.created");
    let image_uri =
        crate::core::notification_preview::local_file_uri(preview.path()).map_err(|error| {
            record_notification_diagnostic("preview_uri", "failed", None);
            format!("Toast preview URI failed: {error}")
        })?;
    let xml = format!(
        "<toast duration=\"short\"><visual><binding template=\"ToastGeneric\"><image placement=\"hero\" src=\"{}\" alt=\"Screenshot preview\"/><text>{}</text></binding></visual></toast>",
        escape_xml_attribute(&image_uri),
        escape_xml_text(message),
    );

    let document = XmlDocument::new().map_err(|error| {
        record_notification_diagnostic("xml_creation", "failed", None);
        format!("Toast XML creation failed: {error}")
    })?;
    document.LoadXml(&HSTRING::from(xml)).map_err(|error| {
        record_notification_diagnostic("xml_parsing", "failed", None);
        format!("Toast XML parsing failed: {error}")
    })?;
    let toast = ToastNotification::CreateToastNotification(&document).map_err(|error| {
        record_notification_diagnostic("toast_creation", "failed", None);
        format!("Toast object creation failed: {error}")
    })?;
    super::trace_event("toast.xml.created");

    // Keep the preview file alive until Explorer reports that the toast was
    // dismissed or failed. This avoids racing Windows' lazy image loading.
    let notification_id = NEXT_NOTIFICATION_ID.fetch_add(1, Ordering::Relaxed);
    let app_id = HSTRING::from(APP_USER_MODEL_ID);
    let notifier =
        ToastNotificationManager::CreateToastNotifierWithId(&app_id).map_err(|error| {
            record_notification_diagnostic("notifier_creation", "failed", Some(error.code().0));
            format!("Toast notifier creation failed: {error}")
        })?;
    record_notification_diagnostic("notifier_creation", "succeeded", None);
    check_notification_setting(notifier.Setting())?;
    let dismissed_pending = Arc::clone(pending);
    let dismissed =
        TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(move |_, _| {
            log::info!("Windows toast dismissed id={notification_id}");
            release_notification(&dismissed_pending, notification_id);
            Ok(())
        });
    let failed_pending = Arc::clone(pending);
    let failed =
        TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(move |_, args| {
            let error_code = args.as_ref().and_then(|args| args.ErrorCode().ok());
            log::error!(
                "Windows toast failed after Show id={notification_id} hresult={error_code:?}"
            );
            record_notification_diagnostic("toast_async", "failed", error_code.map(|code| code.0));
            super::trace_event(&format!(
                "toast.async_failed id={notification_id} hresult={error_code:?}"
            ));
            release_notification(&failed_pending, notification_id);
            Ok(())
        });
    let activated_pending = Arc::clone(pending);
    let activated = TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, _| {
        log::info!("Windows toast activated id={notification_id}");
        release_notification(&activated_pending, notification_id);
        Ok(())
    });
    toast.Activated(&activated).map_err(|error| {
        record_notification_diagnostic("event_registration", "failed", Some(error.code().0));
        format_windows_error(error)
    })?;
    toast.Dismissed(&dismissed).map_err(|error| {
        record_notification_diagnostic("event_registration", "failed", Some(error.code().0));
        format_windows_error(error)
    })?;
    toast.Failed(&failed).map_err(|error| {
        record_notification_diagnostic("event_registration", "failed", Some(error.code().0));
        format_windows_error(error)
    })?;
    record_notification_diagnostic("event_registration", "succeeded", None);

    pending
        .lock()
        .map_err(|_| {
            record_notification_diagnostic("pending_state", "unavailable", None);
            "Screenshot notification cleanup state is unavailable".to_owned()
        })?
        .insert(
            notification_id,
            PendingNotification {
                _toast: toast.clone(),
                _preview: preview,
            },
        );
    if let Err(error) = notifier.Show(&toast) {
        release_notification(pending, notification_id);
        record_notification_diagnostic("toast_submission", "failed", Some(error.code().0));
        return Err(format!("Windows toast Show failed: {error}"));
    }
    record_notification_diagnostic("toast_submission", "accepted_by_windows", None);
    log::info!("Windows toast submitted id={notification_id} app_id={APP_USER_MODEL_ID}");
    Ok(())
}

fn check_notification_setting(
    setting: windows::core::Result<NotificationSetting>,
) -> Result<(), String> {
    match setting {
        Ok(NotificationSetting::Enabled) => {
            record_notification_diagnostic("notification_setting", "enabled", None);
        }
        Ok(setting) => {
            record_notification_diagnostic("notification_setting", "disabled", None);
            record_notification_diagnostic("toast_submission", "blocked_by_windows_setting", None);
            return Err(format!("Windows notifications are disabled ({setting:?})"));
        }
        Err(error) => {
            // Setting() is advisory. On some unpackaged installations it returns
            // ERROR_NOT_FOUND despite a valid notifier. Let Show() report the
            // actual submission result instead of suppressing every toast.
            record_notification_diagnostic(
                "notification_setting",
                "read_failed",
                Some(error.code().0),
            );
            log::warn!("Could not read Windows notification setting: {error}; trying Show");
        }
    }
    Ok(())
}

fn release_notification(pending: &PendingMap, notification_id: u64) {
    if let Ok(mut pending) = pending.lock() {
        pending.remove(&notification_id);
    }
}

struct StaCom;

impl StaCom {
    fn initialize() -> Result<Self, String> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|error| format!("Could not initialize the shortcut COM apartment: {error}"))?;
        Ok(Self)
    }
}

impl Drop for StaCom {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn ensure_start_menu_shortcut() -> Result<(), String> {
    let worker = thread::Builder::new()
        .name("carambola-toast-shortcut".into())
        .spawn(ensure_start_menu_shortcut_on_sta)
        .map_err(|error| format!("Could not start shortcut registration: {error}"))?;
    match worker.join() {
        Ok(result) => result,
        Err(_) => Err("Shortcut registration thread panicked".into()),
    }
}

fn ensure_start_menu_shortcut_on_sta() -> Result<(), String> {
    use std::{os::windows::ffi::OsStrExt, path::PathBuf};
    use windows::Win32::System::Com::STGM_READWRITE;

    let _com = StaCom::initialize()?;
    let raw_programs = unsafe { SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None) }
        .map_err(format_windows_error)?;
    let programs_result = unsafe { raw_programs.to_string() };
    unsafe { CoTaskMemFree(Some(raw_programs.0.cast::<c_void>())) };
    let programs =
        PathBuf::from(programs_result.map_err(|error| {
            format!("Could not resolve the Start Menu Programs folder: {error}")
        })?);
    std::fs::create_dir_all(&programs)
        .map_err(|error| format!("Could not create the Start Menu program folder: {error}"))?;
    let shortcut = programs.join("Carambola.lnk");
    let shortcut_wide = shortcut
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    let link: IShellLinkW = unsafe {
        CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(format_windows_error)?
    };
    let persist: IPersistFile = link.cast().map_err(format_windows_error)?;
    if shortcut.exists() {
        unsafe { persist.Load(PCWSTR(shortcut_wide.as_ptr()), STGM_READWRITE) }
            .map_err(format_windows_error)?;
    }

    let executable = std::env::current_exe()
        .map_err(|error| format!("Could not locate the Carambola executable: {error}"))?;
    let executable_wide = executable
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    unsafe { link.SetPath(PCWSTR(executable_wide.as_ptr())) }.map_err(format_windows_error)?;
    if let Some(directory) = executable.parent() {
        let directory_wide = directory
            .as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>();
        unsafe { link.SetWorkingDirectory(PCWSTR(directory_wide.as_ptr())) }
            .map_err(format_windows_error)?;
    }
    let description = HSTRING::from("Carambola");
    unsafe { link.SetDescription(&description) }.map_err(format_windows_error)?;

    let store: IPropertyStore = link.cast().map_err(format_windows_error)?;
    let mut property = string_property(APP_USER_MODEL_ID)?;
    let set_result = unsafe { store.SetValue(&APP_USER_MODEL_ID_KEY, &property) };
    let clear_result = unsafe { PropVariantClear(&mut property) };
    set_result.map_err(format_windows_error)?;
    clear_result.map_err(format_windows_error)?;
    unsafe { store.Commit() }.map_err(format_windows_error)?;
    unsafe { persist.Save(PCWSTR(shortcut_wide.as_ptr()), true) }.map_err(format_windows_error)?;
    let old_shortcut = programs.join("Carambola Screenshot Notifications.lnk");
    if old_shortcut.exists() {
        std::fs::remove_file(&old_shortcut)
            .map_err(|error| format!("Could not remove the old Carambola shortcut: {error}"))?;
    }
    log::info!("Toast shortcut registered app_id={APP_USER_MODEL_ID}");
    Ok(())
}

/// Append a small, privacy-safe record that remains available for GUI builds
/// launched without a console. Only static stage/result labels and HRESULTs
/// are written; toast text, paths, and screenshot data are never included.
fn record_notification_diagnostic(stage: &'static str, result: &'static str, hresult: Option<i32>) {
    use std::{fs::OpenOptions, io::Write, time::SystemTime};

    let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let directory = std::path::PathBuf::from(local_app_data)
        .join("Carambola")
        .join("logs");
    if std::fs::create_dir_all(&directory).is_err() {
        return;
    }
    let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join("notifications.log"))
    else {
        return;
    };
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let hresult = hresult.map_or_else(|| "-".to_owned(), |code| format!("0x{:08X}", code as u32));
    let _ = writeln!(
        file,
        "unix_seconds={timestamp} app_id={APP_USER_MODEL_ID} stage={stage} result={result} hresult={hresult}"
    );
}

fn string_property(value: &str) -> Result<PROPVARIANT, String> {
    let wide = value.encode_utf16().chain([0]).collect::<Vec<_>>();
    let bytes = wide.len() * std::mem::size_of::<u16>();
    let allocated = unsafe { CoTaskMemAlloc(bytes) }.cast::<u16>();
    if allocated.is_null() {
        return Err("Could not allocate the Windows notification AppUserModelID".into());
    }
    let mut property = PROPVARIANT::default();
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), allocated, wide.len());
        (*property.Anonymous.Anonymous).vt = VT_LPWSTR;
        (*property.Anonymous.Anonymous).Anonymous.pwszVal = PWSTR(allocated);
    }
    Ok(property)
}

fn escape_xml_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_xml_attribute(value: &str) -> String {
    escape_xml_text(value)
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn format_windows_error(error: windows::core::Error) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        check_notification_setting, escape_xml_attribute, escape_xml_text, string_property,
        APP_USER_MODEL_ID,
    };
    use windows::core::{Error, HRESULT};
    use windows::Win32::System::{Com::StructuredStorage::PropVariantClear, Variant::VT_LPWSTR};
    use windows::UI::Notifications::NotificationSetting;

    #[test]
    fn app_id_property_is_a_utf16_string_with_owned_storage() {
        let mut property = string_property(APP_USER_MODEL_ID).unwrap();
        unsafe {
            assert_eq!((*property.Anonymous.Anonymous).vt, VT_LPWSTR);
            let pointer = (*property.Anonymous.Anonymous).Anonymous.pwszVal.0;
            let expected = APP_USER_MODEL_ID.encode_utf16().collect::<Vec<_>>();
            assert_eq!(
                std::slice::from_raw_parts(pointer, expected.len()),
                expected
            );
            PropVariantClear(&mut property).unwrap();
        }
    }

    #[test]
    fn notification_identity_preserves_the_existing_windows_registration() {
        assert_eq!(APP_USER_MODEL_ID, "io.carambola.desktop");
    }

    #[test]
    fn unreadable_setting_does_not_prevent_windows_show_from_running() {
        let not_found = Error::from_hresult(HRESULT(0x80070490_u32 as i32));
        assert!(check_notification_setting(Err(not_found)).is_ok());
        assert!(check_notification_setting(Ok(NotificationSetting::Enabled)).is_ok());
        assert!(check_notification_setting(Ok(NotificationSetting::DisabledForUser)).is_err());
    }

    #[test]
    fn toast_content_is_xml_escaped() {
        assert_eq!(
            escape_xml_text("Copy & save <done>"),
            "Copy &amp; save &lt;done&gt;"
        );
        assert_eq!(
            escape_xml_attribute("file:///C:/A & B.png"),
            "file:///C:/A &amp; B.png"
        );
    }
}
