//! One read-only Settings portal subscription for the desktop panel. The
//! default manual path does not start a thread, open a bus or poll a timer.
use super::{PanelApp, PanelUserEvent};
use futures_lite::{StreamExt, future};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::sync::oneshot;
use zbus::{
    Connection, Proxy,
    zvariant::{OwnedValue, Value},
};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const INTERFACE: &str = "org.freedesktop.portal.Settings";
const NAMESPACE: &str = "org.freedesktop.appearance";
const KEY: &str = "color-scheme";

pub(super) struct Watch {
    dark: Arc<AtomicBool>,
    // Dropping this sender cancels setup, subscription or backoff. Never
    // wait for a D-Bus peer or join a worker on the input thread.
    _stop: oneshot::Sender<()>,
}

impl Watch {
    fn start(name: &'static str, wake: impl Fn() + Send + 'static) -> Self {
        let (stop, cancelled) = oneshot::channel();
        let dark = Arc::new(AtomicBool::new(false));
        let current = dark.clone();
        let _ = std::thread::Builder::new()
            .name("suzaku-appearance".into())
            .spawn(move || {
                let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                let publish = |next| {
                    if current.swap(next, Ordering::AcqRel) != next {
                        wake();
                    }
                };
                runtime.block_on(future::or(
                    async {
                        let _ = cancelled.await;
                    },
                    async {
                        loop {
                            let _ = observe(name, &publish).await;
                            // A missing portal or a lost bus falls back to the user's
                            // light preset. Retry only the read-only subscription.
                            publish(false);
                            tokio::time::sleep(Duration::from_secs(60)).await;
                        }
                    },
                ));
            });
        Self { dark, _stop: stop }
    }
}

// Version 2 ReadOne and SettingChanged use a single variant. Older Read
// returns a nested variant. No preference and unknown values mean light.
fn is_dark(value: &Value<'_>) -> bool {
    matches!(value, Value::U32(1))
        || matches!(value, Value::Value(inner) if matches!(inner.as_ref(), Value::U32(1)))
}

async fn observe(name: &str, publish: &impl Fn(bool)) -> zbus::Result<()> {
    let setup = async {
        let bus = Connection::session().await?;
        let proxy = Proxy::new(&bus, name, PATH, INTERFACE).await?;
        let changes = proxy
            .receive_signal_with_args("SettingChanged", &[(0, NAMESPACE), (1, KEY)])
            .await?;
        // Subscribe first so a transition during the initial read is not lost.
        let args = (NAMESPACE, KEY);
        let value = match proxy.call::<_, _, OwnedValue>("ReadOne", &args).await {
            Ok(v) => v,
            Err(_) => proxy.call::<_, _, OwnedValue>("Read", &args).await?,
        };
        publish(is_dark(&value));
        Ok::<_, zbus::Error>(changes)
    };
    let Ok(changes) = tokio::time::timeout(Duration::from_secs(5), setup).await else {
        return Ok(());
    };
    let mut changes = changes?;
    while let Some(message) = changes.next().await {
        if let Ok((NAMESPACE, KEY, value)) =
            message.body().deserialize::<(&str, &str, OwnedValue)>()
        {
            publish(is_dark(&value));
        }
    }
    Ok(())
}

impl PanelApp {
    pub(super) fn sync_appearance(&mut self) {
        let enabled = self
            .panel
            .as_ref()
            .is_some_and(|p| p.chrome.system_themes.follow);
        if enabled && self.appearance.is_none() {
            let proxy = self.event_proxy.clone();
            self.appearance = Some(Watch::start(PORTAL, move || {
                let _ = proxy.send_event(PanelUserEvent::AppearanceChanged);
            }));
        } else if !enabled {
            self.appearance = None;
        }
        // Wakeups never carry a preset. A late notification after toggling
        // off/on can only read the current subscription's value.
        let dark = self
            .appearance
            .as_ref()
            .is_some_and(|v| v.dark.load(Ordering::Acquire));
        self.apply_system_appearance(dark);
    }

    pub(super) fn apply_system_appearance(&mut self, dark: bool) {
        for state in self.panel.iter_mut().chain(self.settings.iter_mut()) {
            if state.chrome.system_dark == dark {
                continue;
            }
            let before = state.chrome.active_theme();
            state.chrome.system_dark = dark;
            if before != state.chrome.active_theme() {
                state.last_scene = None;
                state.window.request_redraw();
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    struct TestSettings;

    #[zbus::interface(name = "org.freedesktop.portal.Settings")]
    impl TestSettings {
        fn read_one(&self, namespace: &str, key: &str) -> OwnedValue {
            assert_eq!((namespace, key), (NAMESPACE, KEY));
            OwnedValue::from(1u32)
        }
    }

    /// Called by the private settings UI fixture under dbus-run-session.
    /// The fake has its own name. It never requests the real portal name.
    pub(crate) fn assert_portal_round_trip() {
        const NAME: &str = "dev.suzaku.TestAppearance";
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let service = zbus::connection::Builder::session()
                .unwrap()
                .name(NAME)
                .unwrap()
                .serve_at(PATH, TestSettings)
                .unwrap()
                .build()
                .await
                .unwrap();
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let watch = Watch::start(NAME, move || {
                let _ = tx.send(());
            });
            let budget = Duration::from_secs(4);
            assert_eq!(
                tokio::time::timeout(budget, rx.recv()).await.unwrap(),
                Some(())
            );
            assert!(watch.dark.load(Ordering::Acquire));
            for (key, code) in [("unrelated", 0u32), (KEY, 2), (KEY, 1), (KEY, 0)] {
                service
                    .emit_signal(
                        None::<&str>,
                        PATH,
                        INTERFACE,
                        "SettingChanged",
                        &(NAMESPACE, key, Value::U32(code)),
                    )
                    .await
                    .unwrap();
                if key == KEY {
                    assert_eq!(
                        tokio::time::timeout(budget, rx.recv()).await.unwrap(),
                        Some(())
                    );
                    assert_eq!(watch.dark.load(Ordering::Acquire), code == 1);
                }
            }
            drop(watch);
            assert_eq!(tokio::time::timeout(budget, rx.recv()).await.unwrap(), None);
        });
    }

    #[test]
    fn only_a_dark_portal_hint_selects_the_dark_slot() {
        for code in [0, 1, 2, 3, u32::MAX] {
            assert_eq!(is_dark(&Value::U32(code)), code == 1);
            assert_eq!(
                is_dark(&Value::Value(Box::new(Value::U32(code)))),
                code == 1
            );
        }
        assert!(!is_dark(&Value::Bool(true)));
    }
}
