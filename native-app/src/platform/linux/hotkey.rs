//! Linux global capture shortcut service: XGrabKey on X11 and the
//! XDG Desktop Portal GlobalShortcuts interface on Wayland.

use super::{wayland, x11, SessionKind};
use crate::core::{
    hotkey::{HotkeyConfig, RegistrationState},
    settings::ShortcutRegistrar,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use x11rb::connection::Connection as _;

type CaptureCallback = Arc<dyn Fn() + Send + Sync + 'static>;
type StatusCallback = Arc<dyn Fn(RegistrationState, Option<String>) + Send + Sync + 'static>;

fn dispatch_capture(callback: &CaptureCallback) {
    let callback = callback.clone();
    if let Err(error) = slint::invoke_from_event_loop(move || callback()) {
        log::warn!("Could not dispatch the Linux capture shortcut to the UI thread: {error}");
    }
}

enum Command {
    Replace {
        requested: HotkeyConfig,
        reply: std::sync::mpsc::SyncSender<Result<(), String>>,
    },
    Shutdown,
}

pub struct ShortcutService {
    kind: SessionKind,
    sender: async_channel::Sender<Command>,
    state: Arc<Mutex<RegistrationState>>,
    join: Option<JoinHandle<()>>,
}

impl ShortcutService {
    pub fn start<F, S>(on_capture: F, initial: HotkeyConfig, on_status: S) -> Result<Self, String>
    where
        F: Fn() + Send + Sync + 'static,
        S: Fn(RegistrationState, Option<String>) + Send + Sync + 'static,
    {
        let kind = super::session_kind()?;
        let (sender, receiver) = async_channel::unbounded::<Command>();
        let state = Arc::new(Mutex::new(RegistrationState::Failed(0)));
        let callback: CaptureCallback = Arc::new(on_capture);
        let status: StatusCallback = Arc::new(on_status);
        let worker_state = state.clone();
        let join = thread::Builder::new()
            .name("carambola-linux-shortcuts".into())
            .spawn(move || match kind {
                SessionKind::X11 => run_x11(callback, status, initial, receiver, worker_state),
                SessionKind::Wayland => {
                    run_wayland(callback, status, initial, receiver, worker_state);
                }
            })
            .map_err(|error| format!("Could not start the Linux shortcut service: {error}"))?;
        Ok(Self {
            kind,
            sender,
            state,
            join: Some(join),
        })
    }

    pub fn state(&self) -> RegistrationState {
        self.state
            .lock()
            .map(|state| *state)
            .unwrap_or(RegistrationState::Failed(0))
    }

    fn replace_shortcut(
        &mut self,
        current: HotkeyConfig,
        requested: HotkeyConfig,
    ) -> Result<(), String> {
        requested.validate().map_err(str::to_owned)?;
        if requested == current && self.state() == RegistrationState::Registered {
            return Ok(());
        }
        let (reply, result) = std::sync::mpsc::sync_channel(1);
        self.sender
            .send_blocking(Command::Replace { requested, reply })
            .map_err(|_| "The Linux shortcut service has stopped".to_string())?;
        result.recv_timeout(Duration::from_secs(180)).map_err(|_| {
            "Timed out waiting for the desktop portal to finish configuring the shortcut"
                .to_string()
        })?
    }
}

impl ShortcutRegistrar for ShortcutService {
    fn replace(&mut self, current: HotkeyConfig, requested: HotkeyConfig) -> Result<(), String> {
        self.replace_shortcut(current, requested)
    }
}

impl Drop for ShortcutService {
    fn drop(&mut self) {
        let _ = self.sender.send_blocking(Command::Shutdown);
        if self.kind == SessionKind::X11 {
            if let Some(join) = self.join.take() {
                if join.join().is_err() {
                    log::warn!("The X11 shortcut thread panicked during shutdown");
                }
            }
        }
    }
}

fn update_state(
    shared: &Arc<Mutex<RegistrationState>>,
    status: &StatusCallback,
    state: RegistrationState,
    warning: Option<String>,
) {
    if let Ok(mut guard) = shared.lock() {
        *guard = state;
    }
    if let Some(warning) = &warning {
        log::warn!("{warning}");
    }
    status(state, warning);
}

fn apply_x11_shortcut(
    connection: &x11rb::rust_connection::RustConnection,
    root: x11rb::protocol::xproto::Window,
    current: &mut Option<(HotkeyConfig, Vec<(u8, x11rb::protocol::xproto::ModMask)>)>,
    requested: HotkeyConfig,
) -> Result<(), String> {
    if current
        .as_ref()
        .is_some_and(|(configured, _)| *configured == requested)
    {
        return Ok(());
    }
    let grabbed = x11::grab_shortcut(connection, root, requested)?;
    if let Some((_, previous)) = current.take() {
        x11::ungrab_shortcut(connection, root, &previous);
    }
    *current = Some((requested, grabbed));
    Ok(())
}

fn run_x11(
    callback: CaptureCallback,
    status: StatusCallback,
    initial: HotkeyConfig,
    receiver: async_channel::Receiver<Command>,
    shared_state: Arc<Mutex<RegistrationState>>,
) {
    let connection = match x11::connect() {
        Ok((connection, screen_num)) => {
            let root = match x11::root_window(&connection, screen_num) {
                Ok(root) => root,
                Err(error) => {
                    update_state(
                        &shared_state,
                        &status,
                        RegistrationState::Failed(0),
                        Some(error),
                    );
                    return;
                }
            };
            use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt, EventMask};
            let event_mask_result = connection
                .change_window_attributes(
                    root,
                    &ChangeWindowAttributesAux::new()
                        .event_mask(EventMask::KEY_PRESS | EventMask::KEY_RELEASE),
                )
                .map_err(|error| error.to_string())
                .and_then(|cookie| cookie.check().map_err(|error| error.to_string()));
            if let Err(error) = event_mask_result {
                update_state(
                    &shared_state,
                    &status,
                    RegistrationState::Failed(0),
                    Some(format!("Could not select X11 key events: {error}")),
                );
                return;
            }
            let _ = connection.flush();
            Some((connection, root))
        }
        Err(error) => {
            update_state(
                &shared_state,
                &status,
                RegistrationState::Failed(0),
                Some(error),
            );
            None
        }
    };

    let mut current = None;
    if let Some((connection, root)) = &connection {
        match apply_x11_shortcut(connection, *root, &mut current, initial) {
            Ok(()) => update_state(&shared_state, &status, RegistrationState::Registered, None),
            Err(error) => update_state(
                &shared_state,
                &status,
                RegistrationState::Conflict,
                Some(format!("Could not register {}: {error}", initial.display())),
            ),
        }
    }

    let mut last_trigger: Option<Instant> = None;
    loop {
        if connection.is_none() {
            match receiver.recv_blocking() {
                Ok(Command::Shutdown) | Err(_) => break,
                Ok(Command::Replace {
                    requested: _,
                    reply,
                }) => {
                    let _ = reply.send(Err(
                        "The X11 shortcut service could not connect to the display".into(),
                    ));
                }
            }
            continue;
        }
        while let Ok(command) = receiver.try_recv() {
            match command {
                Command::Shutdown => return,
                Command::Replace { requested, reply } => {
                    let (connection, root) = connection.as_ref().expect("checked above");
                    let result = apply_x11_shortcut(connection, *root, &mut current, requested);
                    if result.is_ok() {
                        update_state(&shared_state, &status, RegistrationState::Registered, None);
                    }
                    let _ = reply.send(result);
                }
            }
        }
        let (connection, _root) = connection.as_ref().expect("checked above");
        loop {
            match connection.poll_for_event() {
                Ok(Some(x11rb::protocol::Event::KeyPress(event))) => {
                    let Some((configured, _)) = current.as_ref() else {
                        continue;
                    };
                    let expected_modifiers = x11::modifiers_for_hotkey(*configured);
                    let state = u16::from(event.state);
                    let lock_and_mod2 = u16::from(x11rb::protocol::xproto::ModMask::LOCK)
                        | u16::from(x11rb::protocol::xproto::ModMask::M2);
                    if (state & !lock_and_mod2) == u16::from(expected_modifiers) {
                        let now = Instant::now();
                        let repeated = last_trigger.is_some_and(|previous| {
                            now.duration_since(previous) < Duration::from_millis(250)
                        });
                        if !repeated {
                            last_trigger = Some(now);
                            dispatch_capture(&callback);
                        }
                    }
                }
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(error) => {
                    log::warn!("X11 shortcut event polling failed: {error}");
                    break;
                }
            }
        }
        let _ = connection.flush();
        thread::sleep(Duration::from_millis(20));
    }
    if let (Some((connection, root)), Some((_, grabbed))) = (&connection, &current) {
        x11::ungrab_shortcut(connection, *root, grabbed);
    }
}

struct WaylandBinding {
    connection: zbus::Connection,
    _portal: zbus::Proxy<'static>,
    session: zbus::zvariant::OwnedObjectPath,
    signals: zbus::proxy::SignalStream<'static>,
}

fn async_request_path(connection: &zbus::Connection, token: &str) -> Result<String, String> {
    let unique = connection
        .unique_name()
        .ok_or_else(|| "The session bus did not assign a unique name".to_string())?;
    let sender = unique.as_str().trim_start_matches(':').replace('.', "_");
    Ok(format!(
        "/org/freedesktop/portal/desktop/request/{sender}/{token}"
    ))
}

fn owned_value_string(value: &zbus::zvariant::OwnedValue) -> Result<String, String> {
    let cloned = value.try_clone().map_err(|error| error.to_string())?;
    String::try_from(cloned).map_err(|error| error.to_string())
}

async fn portal_request(
    connection: &zbus::Connection,
    portal: &zbus::Proxy<'_>,
    method: &str,
    token: &str,
    body: &(impl serde::Serialize + zbus::zvariant::DynamicType),
) -> Result<HashMap<String, zbus::zvariant::OwnedValue>, String> {
    let path = async_request_path(connection, token)?;
    let request_proxy: zbus::Proxy<'_> = zbus::proxy::Builder::new(connection)
        .destination(wayland::PORTAL_BUS)
        .map_err(|error| format!("Could not build the portal request proxy: {error}"))?
        .path(path.as_str())
        .map_err(|error| format!("Could not build the portal request path: {error}"))?
        .interface(wayland::REQUEST_INTERFACE)
        .map_err(|error| format!("Could not build the portal request interface: {error}"))?
        .build()
        .await
        .map_err(|error| format!("Could not create the portal request listener: {error}"))?;
    let mut signals = request_proxy
        .receive_signal("Response")
        .await
        .map_err(|error| format!("Could not listen for the portal response: {error}"))?;
    let returned: zbus::zvariant::OwnedObjectPath = portal
        .call(method, body)
        .await
        .map_err(|error| wayland::format_portal_error(method, error))?;
    let mut fallback_signals = None;
    if returned.as_str() != path {
        let fallback: zbus::Proxy<'_> = zbus::proxy::Builder::new(connection)
            .destination(wayland::PORTAL_BUS)
            .map_err(|error| format!("Could not build the portal request proxy: {error}"))?
            .path(returned.as_str())
            .map_err(|error| format!("Could not build the portal request path: {error}"))?
            .interface(wayland::REQUEST_INTERFACE)
            .map_err(|error| format!("Could not build the portal request interface: {error}"))?
            .build()
            .await
            .map_err(|error| format!("Could not open the portal request object: {error}"))?;
        fallback_signals = Some(
            fallback
                .receive_signal("Response")
                .await
                .map_err(|error| format!("Could not listen for the portal response: {error}"))?,
        );
    }
    use futures_lite::StreamExt;
    let message = match fallback_signals.as_mut() {
        Some(signals) => signals.next().await,
        None => signals.next().await,
    }
    .ok_or_else(|| format!("The desktop portal closed the {method} request unexpectedly"))?;
    let (response, results): (u32, HashMap<String, zbus::zvariant::OwnedValue>) = message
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

async fn bind_portal(config: HotkeyConfig) -> Result<WaylandBinding, String> {
    let connection = zbus::Connection::session()
        .await
        .map_err(|error| format!("Could not connect to the desktop session bus: {error}"))?;
    let portal: zbus::Proxy<'static> = zbus::proxy::Builder::new(&connection)
        .destination(wayland::PORTAL_BUS)
        .map_err(|error| format!("Could not address the desktop portal: {error}"))?
        .path(wayland::PORTAL_PATH)
        .map_err(|error| format!("Could not address the desktop portal path: {error}"))?
        .interface(wayland::GLOBAL_SHORTCUTS_INTERFACE)
        .map_err(|error| format!("Could not address the GlobalShortcuts interface: {error}"))?
        .build()
        .await
        .map_err(|error| format!("Could not open the GlobalShortcuts portal: {error}"))?;
    let signals = portal
        .receive_signal("Activated")
        .await
        .map_err(|error| format!("Could not listen for global shortcut activations: {error}"))?;

    let create_token = wayland::next_token("create");
    let session_token = wayland::next_token("session");
    let mut create_options = HashMap::new();
    create_options.insert(
        "handle_token",
        zbus::zvariant::Value::from(create_token.as_str()),
    );
    create_options.insert(
        "session_handle_token",
        zbus::zvariant::Value::from(session_token.as_str()),
    );
    let results = portal_request(
        &connection,
        &portal,
        "CreateSession",
        &create_token,
        &(create_options,),
    )
    .await?;
    let session_string = results
        .get("session_handle")
        .ok_or_else(|| "The GlobalShortcuts portal returned no session handle".to_string())
        .and_then(|value| {
            owned_value_string(value).map_err(|error| {
                format!("The GlobalShortcuts portal returned an invalid session handle: {error}")
            })
        })?;
    let session = zbus::zvariant::OwnedObjectPath::try_from(session_string.as_str())
        .map_err(|error| format!("The portal returned an invalid session path: {error}"))?;

    let bind_token = wayland::next_token("bind");
    let preferred_trigger = wayland::preferred_trigger(config);
    let mut shortcut_options = HashMap::new();
    shortcut_options.insert(
        "description",
        zbus::zvariant::Value::from("Take a screenshot"),
    );
    if let Some(trigger) = preferred_trigger.as_deref() {
        shortcut_options.insert("preferred_trigger", zbus::zvariant::Value::from(trigger));
    }
    let shortcuts = vec![("capture", shortcut_options)];
    let mut bind_options = HashMap::new();
    bind_options.insert(
        "handle_token",
        zbus::zvariant::Value::from(bind_token.as_str()),
    );
    let results = portal_request(
        &connection,
        &portal,
        "BindShortcuts",
        &bind_token,
        &(session.clone(), shortcuts, "", bind_options),
    )
    .await?;
    let bound = results
        .get("shortcuts")
        .ok_or_else(|| "The GlobalShortcuts portal returned no bound shortcuts".to_string())?;
    let shortcuts: Vec<(String, HashMap<String, zbus::zvariant::OwnedValue>)> =
        shortcuts_from_value(bound.clone())?;
    let capture = shortcuts
        .iter()
        .find(|(id, _)| id == "capture")
        .ok_or_else(|| "The desktop portal did not bind the capture shortcut".to_string())?;
    if let Some(description) = capture.1.get("trigger_description") {
        if let Ok(description) = owned_value_string(description) {
            log::info!("Wayland capture shortcut bound as: {description}");
        }
    }
    Ok(WaylandBinding {
        connection,
        _portal: portal,
        session,
        signals,
    })
}

fn shortcuts_from_value(
    value: zbus::zvariant::OwnedValue,
) -> Result<Vec<(String, HashMap<String, zbus::zvariant::OwnedValue>)>, String> {
    Vec::<(String, HashMap<String, zbus::zvariant::OwnedValue>)>::try_from(value)
        .map_err(|error| format!("Could not decode the portal shortcut list: {error}"))
}

async fn close_session(connection: &zbus::Connection, session: &zbus::zvariant::OwnedObjectPath) {
    let builder = zbus::proxy::Builder::<zbus::Proxy<'_>>::new(connection)
        .destination(wayland::PORTAL_BUS)
        .and_then(|builder| builder.path(session.as_str()))
        .and_then(|builder| builder.interface("org.freedesktop.portal.Session"));
    let Ok(builder) = builder else {
        return;
    };
    let Ok(proxy) = builder.build().await else {
        return;
    };
    let _: zbus::Result<()> = proxy.call("Close", &()).await;
}

async fn run_wayland_inner(
    callback: CaptureCallback,
    status: StatusCallback,
    initial: HotkeyConfig,
    receiver: async_channel::Receiver<Command>,
    shared_state: Arc<Mutex<RegistrationState>>,
) {
    let mut binding: Option<WaylandBinding> = None;
    let mut current = initial;
    loop {
        if binding.is_none() {
            match bind_portal(current).await {
                Ok(new_binding) => {
                    binding = Some(new_binding);
                    update_state(&shared_state, &status, RegistrationState::Registered, None);
                }
                Err(error) => {
                    update_state(
                        &shared_state,
                        &status,
                        RegistrationState::Failed(0),
                        Some(format!(
                            "Could not register {} with the desktop portal: {error}",
                            current.display()
                        )),
                    );
                }
            }
        }

        enum Event {
            Signal(Option<zbus::Message>),
            Command(Option<Command>),
        }
        let event = if binding.is_some() {
            use futures_lite::StreamExt;
            let binding_ref = binding.as_mut().expect("checked above");
            let session_path = binding_ref.session.to_string();
            let event = futures_lite::future::race(
                async { Event::Signal(binding_ref.signals.next().await) },
                async { Event::Command(receiver.recv().await.ok()) },
            )
            .await;
            match event {
                Event::Signal(Some(message)) => {
                    if let Ok((session, shortcut_id, _timestamp, _options)) =
                        message.body().deserialize::<(
                            zbus::zvariant::OwnedObjectPath,
                            String,
                            u64,
                            HashMap<String, zbus::zvariant::OwnedValue>,
                        )>()
                    {
                        if session.to_string() == session_path && shortcut_id == "capture" {
                            dispatch_capture(&callback);
                        }
                    }
                    continue;
                }
                Event::Signal(None) => {
                    log::warn!("The Wayland GlobalShortcuts portal connection closed");
                    binding = None;
                    update_state(
                        &shared_state,
                        &status,
                        RegistrationState::Failed(0),
                        Some("The desktop portal disconnected the global shortcut session".into()),
                    );
                    continue;
                }
                Event::Command(command) => Event::Command(command),
            }
        } else {
            Event::Command(receiver.recv().await.ok())
        };

        match event {
            Event::Command(Some(Command::Shutdown)) | Event::Command(None) => {
                if let Some(binding) = binding.take() {
                    close_session(&binding.connection, &binding.session).await;
                }
                break;
            }
            Event::Command(Some(Command::Replace { requested, reply })) => {
                if requested == current
                    && shared_state
                        .lock()
                        .is_ok_and(|state| *state == RegistrationState::Registered)
                {
                    let _ = reply.send(Ok(()));
                    continue;
                }
                match bind_portal(requested).await {
                    Ok(new_binding) => {
                        if let Some(previous) = binding.replace(new_binding) {
                            close_session(&previous.connection, &previous.session).await;
                        }
                        current = requested;
                        update_state(&shared_state, &status, RegistrationState::Registered, None);
                        let _ = reply.send(Ok(()));
                    }
                    Err(error) => {
                        let _ = reply.send(Err(format!(
                            "The desktop portal could not bind {}: {error}",
                            requested.display()
                        )));
                    }
                }
            }
            Event::Signal(_) => {}
        }
    }
}

fn run_wayland(
    callback: CaptureCallback,
    status: StatusCallback,
    initial: HotkeyConfig,
    receiver: async_channel::Receiver<Command>,
    shared_state: Arc<Mutex<RegistrationState>>,
) {
    async_io::block_on(run_wayland_inner(
        callback,
        status,
        initial,
        receiver,
        shared_state,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::hotkey::MOD_CONTROL;

    #[test]
    fn x11_modifier_conversion_uses_x11_masks() {
        let mask = x11::modifiers_for_hotkey(HotkeyConfig {
            modifiers: MOD_CONTROL | crate::core::hotkey::MOD_SHIFT,
            virtual_key: b'S' as u32,
            key_character: 0,
        });
        assert_eq!(
            mask,
            x11rb::protocol::xproto::ModMask::CONTROL | x11rb::protocol::xproto::ModMask::SHIFT
        );
    }

    #[test]
    fn x11_keysym_mapping_accepts_letters_and_function_keys() {
        assert_eq!(
            x11::keysym_for_hotkey(HotkeyConfig {
                modifiers: MOD_CONTROL,
                virtual_key: 0,
                key_character: 's' as u32,
            })
            .unwrap(),
            's' as u32
        );
        assert_eq!(
            x11::keysym_for_hotkey(HotkeyConfig {
                modifiers: MOD_CONTROL,
                virtual_key: 0x70,
                key_character: 0,
            })
            .unwrap(),
            0xffbe
        );
    }
}
