//! BLE daemon: scans for the Elite SQUARE controller, subscribes to its
//! notification characteristic, feeds frames into [`Parser`], dispatches
//! mapped keys via [`KeyboardHandle`], and emits Tauri events for the
//! frontend.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use btleplug::api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use futures::StreamExt;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::time::sleep;
use tracing::{error, info, warn};
use uuid::{Uuid, uuid};

use crate::keyboard::KeyboardHandle;
use crate::parser::{Button, Event, Parser};
use crate::profile::{Action, Profile};

const DEVICE_NAME: &str = "SQUARE";
const CHARACTERISTIC_UUID: Uuid = uuid!("347b0043-7635-408b-8918-8ff3949ce592");
const RECONNECT_SECS: u8 = 5;

const STATUS_EVENT: &str = "ble-status";
const COUNTDOWN_EVENT: &str = "ble-countdown";
const BUTTON_EVENT: &str = "ble-button";

#[derive(Debug, thiserror::Error)]
enum BleError {
    #[error("btleplug: {0}")]
    Bt(#[from] btleplug::Error),
    #[error("no BLE adapter found")]
    NoAdapter,
    #[error("notification characteristic not found")]
    NoCharacteristic,
    #[error("BLE event stream ended unexpectedly")]
    ScanStreamEnded,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Scanning,
    Connected,
    Disconnected,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct BleSnapshot {
    pub status: Status,
    pub countdown: Option<u8>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ButtonEvent {
    Press {
        button: String,
        key: Option<String>,
    },
    Release,
}

/// Shared mutable state owned by the BLE daemon and exposed to Tauri
/// commands so that `set_active_profile` and `save_profile` can hot-reload
/// the active mapping without restarting the daemon. `status` and
/// `countdown` are mirrored from the BLE event stream so the frontend
/// can read the current state on mount instead of racing the first emit.
pub struct DaemonState {
    pub profile: Mutex<Profile>,
    pub toggle_states: Mutex<HashMap<String, bool>>,
    pub status: Mutex<Status>,
    pub countdown: Mutex<Option<u8>>,
    /// Suppress key simulation while our own window is focused — otherwise
    /// the synthesized keystrokes (arrows, Enter…) are caught by the app's
    /// UI and trigger things like the profile selector.
    pub window_focused: AtomicBool,
}

impl DaemonState {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile: Mutex::new(profile),
            toggle_states: Mutex::new(HashMap::new()),
            status: Mutex::new(Status::Disconnected),
            countdown: Mutex::new(None),
            window_focused: AtomicBool::new(true),
        }
    }

    pub fn snapshot(&self) -> BleSnapshot {
        BleSnapshot {
            status: *self.status.lock().unwrap(),
            countdown: *self.countdown.lock().unwrap(),
        }
    }
}

pub struct BleDaemon {
    app: AppHandle,
    state: Arc<DaemonState>,
    keyboard: KeyboardHandle,
}

impl BleDaemon {
    pub fn new(app: AppHandle, state: Arc<DaemonState>, keyboard: KeyboardHandle) -> Self {
        Self {
            app,
            state,
            keyboard,
        }
    }

    pub async fn run(self) {
        let mut first = true;
        loop {
            if !first {
                self.emit_status(Status::Disconnected);
                for s in (1..=RECONNECT_SECS).rev() {
                    self.emit_countdown(s);
                    sleep(Duration::from_secs(1)).await;
                }
            }
            first = false;

            self.emit_status(Status::Scanning);
            info!("scanning for {DEVICE_NAME}...");
            match self.connect_and_listen().await {
                Ok(()) => info!("device disconnected"),
                Err(e) => error!("ble error: {e}"),
            }
        }
    }

    async fn connect_and_listen(&self) -> Result<(), BleError> {
        let manager = Manager::new().await?;
        let adapter = manager
            .adapters()
            .await?
            .into_iter()
            .next()
            .ok_or(BleError::NoAdapter)?;

        // Subscribe before scanning to avoid missing the first advertisement.
        let events = adapter.events().await?;
        adapter.start_scan(ScanFilter::default()).await?;
        let peripheral = Self::find_square(&adapter, events).await?;
        let _ = adapter.stop_scan().await;

        Self::connect_with_retry(&peripheral).await?;
        peripheral.discover_services().await?;
        let target = peripheral
            .characteristics()
            .into_iter()
            .find(|c| c.uuid == CHARACTERISTIC_UUID)
            .ok_or(BleError::NoCharacteristic)?;
        peripheral.subscribe(&target).await?;

        info!("connected to {DEVICE_NAME}");
        self.emit_status(Status::Connected);

        let mut notifications = peripheral.notifications().await?;
        let mut parser = Parser::new();
        while let Some(notif) = notifications.next().await {
            if notif.uuid != CHARACTERISTIC_UUID {
                continue;
            }
            for event in parser.process(&notif.value) {
                self.handle_event(event);
            }
        }
        Ok(())
    }

    /// A freshly powered-on SQUARE can take 15-25s before its GATT services
    /// are resolvable, so the first `connect()` calls fail with a service
    /// discovery timeout. The link itself is established, so retrying in
    /// place just re-awaits resolution — far faster than tearing down the
    /// scan and starting a new cycle.
    async fn connect_with_retry(peripheral: &Peripheral) -> Result<(), BleError> {
        const MAX_ATTEMPTS: u32 = 6;
        let mut last_err = None;
        for attempt in 1..=MAX_ATTEMPTS {
            match peripheral.connect().await {
                Ok(()) => return Ok(()),
                Err(e) => {
                    warn!("connect attempt {attempt}/{MAX_ATTEMPTS} failed: {e}");
                    last_err = Some(e);
                }
            }
        }
        Err(BleError::Bt(last_err.unwrap()))
    }

    async fn find_square(
        adapter: &Adapter,
        mut events: std::pin::Pin<Box<dyn futures::Stream<Item = CentralEvent> + Send>>,
    ) -> Result<Peripheral, BleError> {
        // Only act on events tied to a freshly received advertisement.
        // `DeviceDiscovered` is intentionally ignored: it also fires for
        // peripherals known from a previous session, and trying to connect
        // to one that's currently powered off burns a full reconnect cycle.
        while let Some(event) = events.next().await {
            let id = match event {
                CentralEvent::DeviceUpdated(id)
                | CentralEvent::ManufacturerDataAdvertisement { id, .. }
                | CentralEvent::ServiceDataAdvertisement { id, .. } => id,
                _ => continue,
            };
            let Ok(p) = adapter.peripheral(&id).await else {
                continue;
            };
            if let Ok(Some(props)) = p.properties().await
                && props.local_name.as_deref() == Some(DEVICE_NAME)
            {
                return Ok(p);
            }
        }
        Err(BleError::ScanStreamEnded)
    }

    fn handle_event(&self, event: Event) {
        match event {
            Event::Pressed(button) => self.handle_press(button),
            Event::Released => {
                let _ = self.app.emit(BUTTON_EVENT, ButtonEvent::Release);
            }
        }
    }

    fn handle_press(&self, button: Button) {
        let key = self.resolve_key(button);
        let focused = self.state.window_focused.load(Ordering::Relaxed);
        match &key {
            Some(k) if focused => {
                info!("[{}] → key: {} (suppressed: window focused)", button.name(), k);
            }
            Some(k) => {
                self.keyboard.click(k.clone());
                info!("[{}] → key: {}", button.name(), k);
            }
            None => info!("[{}] → no action", button.name()),
        }
        let _ = self.app.emit(
            BUTTON_EVENT,
            ButtonEvent::Press {
                button: button.name().to_string(),
                key,
            },
        );
    }

    fn resolve_key(&self, button: Button) -> Option<String> {
        let action = self
            .state
            .profile
            .lock()
            .ok()?
            .buttons
            .get(button.name())?
            .clone();
        let key = match action {
            Action::Single(k) => k,
            Action::Toggle(pair) => {
                let mut states = self.state.toggle_states.lock().ok()?;
                let state = states.entry(button.name().to_string()).or_insert(false);
                let key = pair[*state as usize].clone();
                *state = !*state;
                key
            }
        };
        // An empty key means the button is intentionally unmapped — treat as no-op.
        (!key.is_empty()).then_some(key)
    }

    fn emit_status(&self, status: Status) {
        *self.state.status.lock().unwrap() = status;
        if !matches!(status, Status::Disconnected) {
            *self.state.countdown.lock().unwrap() = None;
        }
        let _ = self.app.emit(STATUS_EVENT, status);
    }

    fn emit_countdown(&self, seconds: u8) {
        *self.state.countdown.lock().unwrap() = Some(seconds);
        let _ = self.app.emit(COUNTDOWN_EVENT, seconds);
    }
}
