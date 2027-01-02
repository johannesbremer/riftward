mod audio;
#[cfg(target_arch = "wasm32")]
mod browser_fields;
mod clipboard;
#[cfg(any(target_arch = "wasm32", test))]
mod desktop_download;
#[cfg(test)]
mod fixtures;
mod hud;
mod locale;
mod models;
mod net;
mod performance;
mod preferences;
#[cfg(feature = "promo")]
#[path = "../../../scripts/promo/capture.rs"]
mod promo;
mod scene;
mod session;
mod theme;
mod tiles;
mod touch;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod updater;

use bevy::{
    diagnostic::FrameCount,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    window::{PresentMode, WindowResolution},
};
pub use session::Options;
use session::Session;

#[cfg(target_os = "android")]
#[bevy_main]
pub fn main() {
    run();
}

/// Shared Bevy entry point for native windows, the browser canvas and touch devices.
pub fn run() {
    let args = Options::parse();
    #[cfg(feature = "promo")]
    if let Some(track) = std::env::var_os("PROMO_TRACK") {
        promo::run(args, track);
        return;
    }
    build_app(args).add_systems(Update, capture.after(hud::draw)).run();
}

/// Build the same client for interactive play and scripted render measurements.
pub fn build_app(args: Options) -> App {
    configure(args, false)
}

fn configure(args: Options, filming: bool) -> App {
    let mut game = Session::new(&args);
    if filming {
        game.game = rift_arena::Game::on_map(game.arena);
    }
    let mut app = App::new();
    let sound = game.audio_available;
    let mut plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Farsiege".into(),
            #[cfg(target_os = "linux")]
            name: Some("io.github.johannesbremer.riftward".into()),
            // Match the HUD without asking the desktop settings portal for a color scheme.
            #[cfg(target_os = "linux")]
            window_theme: Some(bevy::window::WindowTheme::Dark),
            resolution: if filming {
                WindowResolution::new(1920, 1080).with_scale_factor_override(1.)
            } else if args.screenshot.is_some() {
                WindowResolution::new(1360, 800).with_scale_factor_override(1.)
            } else {
                WindowResolution::new(1360, 800)
            },
            present_mode: if filming { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
            focused: args.screenshot.is_none(),
            #[cfg(target_arch = "wasm32")]
            canvas: Some("#farsiege".into()),
            #[cfg(target_arch = "wasm32")]
            fit_canvas_to_parent: true,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            mode: bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            #[cfg(any(target_os = "android", target_os = "ios"))]
            resizable: false,
            #[cfg(target_os = "ios")]
            prefers_status_bar_hidden: true,
            #[cfg(target_os = "ios")]
            prefers_home_indicator_hidden: true,
            #[cfg(target_os = "ios")]
            preferred_screen_edges_deferring_system_gestures: bevy::window::ScreenEdge::Bottom,
            ..default()
        }),
        ..default()
    });
    // On macOS, tearing down the window during a pipelined Metal present can
    // deadlock the render and main threads. Only serialize CLI captures.
    #[cfg(not(target_arch = "wasm32"))]
    if filming || (cfg!(target_os = "macos") && args.screenshot.is_some()) {
        plugins = plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>();
    }
    if !sound {
        plugins = plugins.disable::<bevy::audio::AudioPlugin>();
    }
    app.insert_resource(game)
        .add_plugins(plugins)
        .add_plugins(scene::scenery_plugin)
        .insert_resource(args)
        .init_resource::<hud::Hotspots>()
        .add_systems(Startup, (scene::init, hud::init));
    if filming {
        return app;
    }
    app.add_systems(
        Update,
        (
            touch::read,
            session::control,
            session::simulate,
            scene::rebuild,
            scene::camera,
            scene::draw,
            hud::draw,
        )
            .chain(),
    );
    if sound {
        app.add_systems(Startup, audio::init).add_systems(Update, audio::play.after(hud::draw));
    }
    #[cfg(target_arch = "wasm32")]
    app.add_systems(PostUpdate, browser_state);
    app
}

// Keep the HTML loader and browser escape behavior in sync with the real Bevy window.
#[cfg(target_arch = "wasm32")]
fn browser_state(mut game: ResMut<Session>, frames: Res<FrameCount>, mut last: Local<Option<session::Page>>) {
    use session::Page;
    if frames.0 < 5 {
        return;
    }
    let Some(canvas) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("farsiege"))
    else {
        return;
    };
    if canvas.has_attribute("data-unlocked") {
        let _ = canvas.remove_attribute("data-unlocked");
        if game.page == Page::Play {
            game.page = Page::Pause;
        }
    }
    if game.touch.active != canvas.has_attribute("data-touch") {
        let _ = canvas.toggle_attribute("data-touch");
    }
    let offer_reload = game.page == Page::Menu && game.update_required;
    if offer_reload != canvas.has_attribute("data-update-required") {
        let _ = canvas.toggle_attribute("data-update-required");
    }
    if *last == Some(game.page) {
        return;
    }
    *last = Some(game.page);
    let screen = match game.page {
        Page::Menu => "menu",
        Page::Play => "play",
        Page::Guide => "guide",
        Page::Pause => "paused",
        Page::Connecting => "connecting",
        Page::Teams => "teams",
        Page::Craft => "craft",
    };
    let _ = canvas.set_attribute("data-screen", screen);
}

// Capture the actual window through Bevy's render graph. F12 is also available during play.
fn capture(
    mut commands: Commands,
    count: Res<FrameCount>,
    args: Res<Options>,
    keys: Res<ButtonInput<KeyCode>>,
    mut requested: Local<bool>,
    game: Res<Session>,
) {
    if args.screenshot.is_none()
        && !cfg!(any(target_arch = "wasm32", target_os = "ios", target_os = "android"))
        && keys.just_pressed(KeyCode::F12)
    {
        let directory = if cfg!(target_os = "linux") && std::env::var_os("FLATPAK_ID").is_some() {
            // The sandbox owns this directory. Saving a frame never needs host Pictures access.
            std::env::var_os("XDG_DATA_HOME")
                .map(|data| std::path::PathBuf::from(data).join("screenshots"))
                .filter(|dir| std::fs::create_dir_all(dir).is_ok())
        } else {
            std::env::var_os("HOME")
                .map(|home| std::path::PathBuf::from(home).join("Pictures"))
                .filter(|dir| dir.is_dir())
        }
        .unwrap_or_else(std::env::temp_dir);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let path = directory.join(format!("Farsiege-{stamp}.png"));
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if let Some(path) = &args.screenshot
        && !*requested
        && count.0 >= 48
        && ((!matches!(game.page, session::Page::Connecting | session::Page::Teams)
            && (game.connection.is_none() || game.me().ack > 0))
            || count.0 > 3600)
    {
        // GPU readback is asynchronous, especially on software adapters. Exit
        // only after the capture event has reached the synchronous disk writer.
        let mut save = save_to_disk(path.clone());
        commands.spawn(Screenshot::primary_window()).observe(
            move |image: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                save(image);
                exit.write(AppExit::Success);
            },
        );
        *requested = true;
    }
}
