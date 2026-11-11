//! Tony Stark's pixelated workshop in the menu bar: a Rust port of ../main.js.
//!
//! A two-frame tray animation whose speed follows system CPU load
//! (checked every 2 s), with theme-aware frames and the same tray menu.

use std::time::{Duration, Instant};

use sysinfo::{CpuRefreshKind, RefreshKind, System};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const CPU_CHECK_EVERY: Duration = Duration::from_secs(2);
const DEFAULT_FRAME_INTERVAL: Duration = Duration::from_millis(1000);

macro_rules! frame {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name))
    };
}
static DARK_FRAMES: [&[u8]; 2] = [frame!("frame1_dark.rgba"), frame!("frame2_dark.rgba")];
static LIGHT_FRAMES: [&[u8]; 2] = [frame!("frame1_light.rgba"), frame!("frame2_light.rgba")];
#[cfg(target_os = "macos")]
static DARK_PNGS: [&[u8]; 2] = [frame!("frame1_dark.png"), frame!("frame2_dark.png")];
#[cfg(target_os = "macos")]
static LIGHT_PNGS: [&[u8]; 2] = [frame!("frame1_light.png"), frame!("frame2_light.png")];

/// Pre-built native images for the current theme.
///
/// `TrayIcon::set_icon` PNG-encodes the RGBA buffer, decodes it into a fresh
/// NSImage and re-measures the status item on *every* call. Doing that per
/// animation frame cost more CPU than the whole Electron app, so on macOS the
/// NSImages are built once per theme load and swapped straight onto the
/// status bar button (same size, so no relayout is needed).
#[cfg(target_os = "macos")]
mod native {
    use objc2::rc::Retained;
    use objc2::{AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::NSImage;
    use objc2_foundation::{NSData, NSSize};
    use tray_icon::TrayIcon;

    pub struct Frames(Vec<Retained<NSImage>>);

    impl Frames {
        pub fn new(pngs: &[&[u8]]) -> Self {
            Self(
                pngs.iter()
                    .map(|png| {
                        let data = NSData::with_bytes(png);
                        let img = NSImage::initWithData(NSImage::alloc(), &data)
                            .expect("embedded PNG decodes");
                        img.setSize(NSSize::new(22.0, 22.0));
                        img
                    })
                    .collect(),
            )
        }

        pub fn show(&self, tray: &TrayIcon, i: usize) {
            let mtm = MainThreadMarker::new().expect("main thread");
            if let Some(button) = tray.ns_status_item().and_then(|s| s.button(mtm)) {
                button.setImage(Some(&self.0[i]));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum ThemeOverride {
    Auto,
    Light,
    Dark,
}

/// Same thresholds as the Electron version.
fn interval_for_load(load: f32) -> Duration {
    Duration::from_millis(match load {
        l if l > 60.0 => 100,
        l if l > 30.0 => 200,
        l if l > 10.0 => 500,
        _ => 1000,
    })
}

#[cfg(target_os = "macos")]
fn system_is_dark() -> bool {
    use objc2_foundation::{ns_string, NSUserDefaults};
    // AppleInterfaceStyle is "Dark" in dark mode and absent in light mode.
    NSUserDefaults::standardUserDefaults()
        .stringForKey(ns_string!("AppleInterfaceStyle"))
        .is_some_and(|s| s.to_string().eq_ignore_ascii_case("dark"))
}

#[cfg(not(target_os = "macos"))]
fn system_is_dark() -> bool {
    true
}

struct Animator {
    tray: TrayIcon,
    frames: Vec<Icon>,
    #[cfg(target_os = "macos")]
    native: Option<native::Frames>,
    current: usize,
    animating: bool,
    interval: Duration,
    next_frame: Instant,
    next_cpu_check: Instant,
    theme: ThemeOverride,
    menubar_dark: bool,
    sys: System,
}

impl Animator {
    fn new(tray: TrayIcon) -> Self {
        let now = Instant::now();
        let sys = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::nothing().with_usage()),
        )
        .expect("failed to init sysinfo");
        let mut a = Self {
            tray,
            frames: Vec::new(),
            #[cfg(target_os = "macos")]
            native: None,
            current: 0,
            animating: true,
            interval: DEFAULT_FRAME_INTERVAL,
            next_frame: now + DEFAULT_FRAME_INTERVAL,
            next_cpu_check: now + CPU_CHECK_EVERY,
            theme: ThemeOverride::Auto,
            menubar_dark: system_is_dark(),
            sys,
        };
        a.load_frames();
        a
    }

    fn detect_dark(&self) -> bool {
        match self.theme {
            ThemeOverride::Light => false,
            ThemeOverride::Dark => true,
            ThemeOverride::Auto => system_is_dark(),
        }
    }

    fn load_frames(&mut self) {
        self.menubar_dark = self.detect_dark();
        let (set, label) = if self.menubar_dark {
            (&DARK_FRAMES, "dark")
        } else {
            (&LIGHT_FRAMES, "light")
        };
        let size: u32 = env!("FRAME_SIZE").parse().unwrap();
        self.frames = set
            .iter()
            .map(|rgba| Icon::from_rgba(rgba.to_vec(), size, size).expect("valid frame"))
            .collect();
        // Through tray-icon once, so it sizes the status item and click target.
        let _ = self.tray.set_icon(Some(self.frames[self.current].clone()));
        #[cfg(target_os = "macos")]
        {
            let pngs = if self.menubar_dark { &DARK_PNGS } else { &LIGHT_PNGS };
            self.native = Some(native::Frames::new(pngs));
        }
        println!("Frames loaded successfully ({label} menubar, override: {:?})", self.theme);
    }

    fn show_current(&self) {
        #[cfg(target_os = "macos")]
        if let Some(native) = &self.native {
            native.show(&self.tray, self.current);
            return;
        }
        let _ = self.tray.set_icon(Some(self.frames[self.current].clone()));
    }

    fn next_frame(&mut self) {
        self.current = (self.current + 1) % self.frames.len();
        self.show_current();
    }

    fn check_cpu(&mut self) {
        self.sys.refresh_cpu_usage();
        let load = self.sys.global_cpu_usage();
        let interval = interval_for_load(load);
        println!("CPU Load: {load:.2}%, Animation Interval: {}ms", interval.as_millis());
        if interval != self.interval {
            self.interval = interval;
            self.next_frame = Instant::now() + interval;
        }
        // Electron reacted to nativeTheme 'updated'; polling on this tick is
        // equivalent for a menu bar icon and costs one defaults lookup.
        if self.theme == ThemeOverride::Auto && system_is_dark() != self.menubar_dark {
            println!("Theme change detected, reloading frames...");
            self.load_frames();
        }
    }

    fn toggle(&mut self) {
        self.animating = !self.animating;
        if self.animating {
            // The Electron version never actually resumed here (isAnimating
            // stayed false); this resumes at the default speed.
            let now = Instant::now();
            self.interval = DEFAULT_FRAME_INTERVAL;
            self.next_frame = now + self.interval;
            self.next_cpu_check = now + CPU_CHECK_EVERY;
            println!("Animation started");
        } else {
            println!("Animation stopped");
        }
    }

    /// Advance whatever timers are due, return when to wake next.
    fn tick(&mut self, now: Instant) -> ControlFlow {
        if !self.animating {
            return ControlFlow::Wait;
        }
        if now >= self.next_cpu_check {
            self.check_cpu();
            self.next_cpu_check = now + CPU_CHECK_EVERY;
        }
        if now >= self.next_frame {
            self.next_frame();
            self.next_frame = now + self.interval;
        }
        ControlFlow::WaitUntil(self.next_frame.min(self.next_cpu_check))
    }
}

enum UserEvent {
    Menu(MenuEvent),
}

fn main() {
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        // No Dock icon, like app.dock.hide().
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }

    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = proxy.send_event(UserEvent::Menu(e));
    }));

    let toggle = MenuItem::new("Toggle Animation", true, None);
    let refresh = MenuItem::new("Refresh Frames (Theme)", true, None);
    let theme_auto = MenuItem::new("Auto (System Detection)", true, None);
    let theme_light = MenuItem::new("Force Light Menubar (Use Black Frames)", true, None);
    let theme_dark = MenuItem::new("Force Dark Menubar (Use Original Frames)", true, None);
    let debug = MenuItem::new("Debug Theme Info", true, None);
    let quit = MenuItem::new("Quit", true, None);
    let theme_menu =
        Submenu::with_items("Theme Override", true, &[&theme_auto, &theme_light, &theme_dark])
            .unwrap();
    let menu = Menu::with_items(&[
        &toggle,
        &PredefinedMenuItem::separator(),
        &refresh,
        &theme_menu,
        &debug,
        &quit,
    ])
    .unwrap();

    let mut menu = Some(menu);
    let mut animator: Option<Animator> = None;

    event_loop.run(move |event, _, control_flow| match event {
        // The tray must be created once the event loop is running on macOS.
        Event::NewEvents(StartCause::Init) => {
            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu.take().unwrap()))
                .with_tooltip("Tony Stark's Workshop - Pixelated Iron Man Animation")
                .build()
                .expect("failed to create tray icon");
            let a = Animator::new(tray);
            *control_flow = ControlFlow::WaitUntil(a.next_frame.min(a.next_cpu_check));
            animator = Some(a);
        }
        Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
            if let Some(a) = animator.as_mut() {
                *control_flow = a.tick(Instant::now());
            }
        }
        Event::UserEvent(UserEvent::Menu(e)) => {
            let Some(a) = animator.as_mut() else { return };
            let id = e.id();
            if id == toggle.id() {
                a.toggle();
            } else if id == refresh.id() {
                println!("Manually refreshing frames...");
                a.load_frames();
            } else if id == theme_auto.id() {
                a.theme = ThemeOverride::Auto;
                a.load_frames();
            } else if id == theme_light.id() {
                a.theme = ThemeOverride::Light;
                a.load_frames();
            } else if id == theme_dark.id() {
                a.theme = ThemeOverride::Dark;
                a.load_frames();
            } else if id == debug.id() {
                println!(
                    "Debug Theme Info:\n  - system dark: {}\n  - override: {:?}\n  - current frame set: {}",
                    system_is_dark(),
                    a.theme,
                    if a.menubar_dark { "Dark (original)" } else { "Light (black)" }
                );
            } else if id == quit.id() {
                *control_flow = ControlFlow::Exit;
                return;
            }
            *control_flow = a.tick(Instant::now());
        }
        _ => {}
    });
}
