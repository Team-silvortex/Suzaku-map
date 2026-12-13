//! Opt-in Linux first-frame and repeated window lifetime probe. Uses synthetic
//! contents, a private display and fresh data directories. No desktop input.
use super::*;
use winit::platform::x11::EventLoopBuilderExtX11;

#[test]
#[ignore = "requires an isolated Xvfb session with SUZAKU_PANEL_NATIVE_QA=1"]
fn profile_first_frame_and_window_lifetimes() {
    assert_eq!(std::env::var("SUZAKU_PANEL_NATIVE_QA").as_deref(), Ok("1"));
    for key in [
        "XDG_RUNTIME_DIR",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "SUZAKU_IME_CONFIG",
    ] {
        let path = std::env::var_os(key).unwrap();
        assert!(std::path::Path::new(&path).starts_with(std::env::temp_dir()));
    }
    assert_ne!(
        std::env::var("DISPLAY").unwrap().split('.').next().unwrap(),
        ":0"
    );
    let cycles = std::env::var("SUZAKU_PROFILE_CYCLES")
        .map_or(12, |value| value.parse::<usize>().unwrap())
        .clamp(1, 100);
    let started = Instant::now();
    let events = EventLoop::<PanelUserEvent>::with_user_event()
        .with_any_thread(true)
        .build()
        .unwrap();
    suzaku_map::lexicon::packs::initialize_current();
    let mut profile = WindowProfile {
        app: PanelApp::new(events.create_proxy(), None),
        started,
        cycles,
        completed: 0,
    };
    events.run_app(&mut profile).unwrap();
    assert_eq!(profile.completed, cycles);
}

struct WindowProfile {
    app: PanelApp,
    started: Instant,
    cycles: usize,
    completed: usize,
}

fn sample(name: &str, cycle: usize, init: Duration, total: Duration) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let field = |key: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse::<u64>()
            .unwrap()
    };
    println!(
        "window-profile {name} {cycle} {} {} {} {} {}",
        init.as_micros(),
        total.as_micros(),
        field("VmRSS:"),
        field("VmHWM:"),
        field("Threads:")
    );
}

fn first_frame(state: &mut PanelState) {
    state.render().expect("present synthetic window");
    assert!(state.last_scene.is_some(), "first frame was deferred");
}

impl ApplicationHandler<PanelUserEvent> for WindowProfile {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        let window = Arc::new(events.create_window(panel_window_attributes()).unwrap());
        let mut panel = pollster::block_on(PanelState::new(window)).unwrap();
        panel.intro = quick_start::Intro::at_launch();
        finish_main_window_creation(&panel.window, events);
        let init = self.started.elapsed();
        first_frame(&mut panel);
        sample("main", 0, init, self.started.elapsed());
        println!("window-font {}", panel.font_atlas.status_label());
        self.app.panel = Some(panel);
        self.app.panel_visible = true;
        events.set_control_flow(ControlFlow::Poll);
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.completed == self.cycles {
            events.exit();
            return;
        }
        self.completed += 1;
        let app = &mut self.app;
        let start = Instant::now();
        app.open_settings(events);
        let init = start.elapsed();
        let settings = app.settings.as_mut().unwrap();
        let old_settings = Arc::downgrade(&settings.window);
        first_frame(settings);
        sample("settings", self.completed, init, start.elapsed());
        app.panel.as_mut().unwrap().chrome.settings_open = false;
        app.sync_settings_window(events);
        assert!(old_settings.upgrade().is_none());

        let start = Instant::now();
        app.open_assistant(events);
        let init = start.elapsed();
        let assistant = app.assistant.as_mut().unwrap();
        let old_assistant = Arc::downgrade(&assistant.window);
        first_frame(assistant);
        sample("assistant", self.completed, init, start.elapsed());
        app.close_assistant();
        assert!(old_assistant.upgrade().is_none());
        first_frame(app.panel.as_mut().unwrap());
        sample("closed", self.completed, Duration::ZERO, Duration::ZERO);
    }

    fn exiting(&mut self, events: &ActiveEventLoop) {
        self.app.exiting(events);
    }
}
