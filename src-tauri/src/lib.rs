mod files;
mod online;
mod library;
mod player;
mod rest;
#[cfg(not(target_os = "android"))]
mod tray;

use library::{Library, Origin, Settings, Store, Wallpaper};
#[cfg(target_os = "android")]
use library::Notifications;
use player::{Clip, Display};
use rest::{Power, Reason};
use serde::Serialize;
#[cfg(target_os = "android")]
use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf, sync::{Mutex, MutexGuard}};
#[cfg(target_os = "android")]
use std::fs;
#[cfg(not(target_os = "android"))]
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
#[cfg(not(target_os = "android"))]
use tauri::{WebviewUrl, WebviewWindowBuilder};
#[cfg(not(target_os = "android"))]
use tauri_plugin_autostart::ManagerExt;

#[cfg(not(target_os = "android"))]
const LOOK_AGAIN: Duration = Duration::from_secs(2);
#[cfg(not(target_os = "android"))]
const LOOKS_PER_BATTERY_CHECK: u32 = 10;

pub struct Neko {
    store: Store,
    library: Mutex<Library>,
    displays: Mutex<Vec<Display>>,
    resting: Mutex<HashMap<String, Reason>>,
    power: Mutex<Power>,
    /// Set by NEKO_HOME: use another folder and leave the system's own settings alone.
    is_trial: bool,
}

/// Everything the window needs to draw itself.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct View { library: Library, displays: Vec<Display>, resting: HashMap<String, Reason>, folder: PathBuf, version: &'static str, system: &'static str }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AndroidWallpaperRequest { file: String, name: String, kind: String, start: f64, end: f64, sound: bool, volume: f32 }

#[cfg(target_os = "android")]
struct AndroidWallpaper(tauri::plugin::PluginHandle<tauri::Wry>);

#[cfg(target_os = "android")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AndroidAudioRequest { sound: bool, volume: f32 }

#[cfg(target_os = "android")]
struct AndroidMediaPicker(tauri::plugin::PluginHandle<tauri::Wry>);

#[cfg(target_os = "android")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AndroidPickerRequest { multiple: bool }

#[cfg(target_os = "android")]
#[derive(Deserialize)]
struct AndroidPickerResult { files: Vec<String> }

#[cfg(target_os = "android")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AndroidNotificationSettings { download_done: bool, wallpaper_applied: bool, wallpaper_problem: bool }

#[cfg(target_os = "android")]
impl From<Notifications> for AndroidNotificationSettings {
    fn from(settings: Notifications) -> Self {
        Self { download_done: settings.download_done, wallpaper_applied: settings.wallpaper_applied, wallpaper_problem: settings.wallpaper_problem }
    }
}

#[cfg(target_os = "android")]
#[derive(Deserialize)]
struct AndroidNotificationStatus { allowed: bool }

#[cfg(target_os = "android")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AndroidNotificationRequest { event: String, name: String }

#[cfg(target_os = "android")]
#[derive(Deserialize)]
struct AndroidNotificationResult { sent: bool }

#[cfg(target_os = "android")]
#[derive(Deserialize)]
struct AndroidApplyResult { applied: bool }

impl Neko {
    fn library(&self) -> MutexGuard<'_, Library> { self.library.lock().unwrap() }

    fn view(&self) -> View {
        let library = self.library().clone();
        View { library, displays: self.displays.lock().unwrap().clone(), resting: self.resting.lock().unwrap().clone(), folder: self.store.home.join("files"), version: env!("CARGO_PKG_VERSION"), system: std::env::consts::OS }
    }

    fn clip(&self, wallpaper: &Wallpaper, settings: &Settings) -> Clip {
        Clip {
            wallpaper: wallpaper.id.clone(), file: self.store.file(&wallpaper.file), still: self.store.file(&wallpaper.still), is_video: wallpaper.kind == library::Kind::Video,
            start: wallpaper.start, end: wallpaper.end, movement: wallpaper.movement, speed: settings.speed,
        }
    }
}

/// Changes the library, saves it, then brings the desktop and the window up to date.
pub fn change(app: &AppHandle, edit: impl FnOnce(&mut Library)) {
    let neko = app.state::<Neko>();
    let saved = { let mut library = neko.library(); edit(&mut library); neko.store.save(&library) };
    if let Err(problem) = saved { eprintln!("Neko could not save: {problem}"); }
    refresh(app);
}

fn refresh(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || { show_all(&handle); look_around(&handle); announce(&handle); });
}

fn announce(app: &AppHandle) {
    #[cfg(not(target_os = "android"))]
    tray::update(app);
    let _ = app.emit("changed", app.state::<Neko>().view());
}

/// Puts the remembered wallpaper on every connected display. Runs on the main thread.
fn show_all(app: &AppHandle) {
    let neko = app.state::<Neko>();
    let displays = player::displays();
    player::keep_only(&displays);
    let library = neko.library().clone();
    let mut before = HashMap::new();
    for display in &displays {
        let Some(wallpaper) = library.wallpaper_for(&display.id) else { continue };
        let clip = neko.clip(wallpaper, &library.settings);
        player::show(display, &clip, library.settings.fade_seconds);
        if neko.is_trial || !library.settings.set_system_picture { continue }
        let current = player::system_picture(&display.id);
        if current.as_ref() == Some(&clip.still) { continue }
        if let Some(picture) = current.filter(|p| !p.starts_with(&neko.store.home)) { before.insert(display.id.clone(), picture.to_string_lossy().into_owned()); }
        player::set_system_picture(&display.id, &clip.still);
    }
    *neko.displays.lock().unwrap() = displays;
    if !before.is_empty() {
        let mut library = neko.library();
        library.before_neko.extend(before);
        let _ = neko.store.save(&library);
    }
}

/// Rests the wallpapers nobody can see. Returns true if anything changed. Runs on the main thread.
fn look_around(app: &AppHandle) -> bool {
    let neko = app.state::<Neko>();
    let (displays, windows, power) = (neko.displays.lock().unwrap().clone(), player::windows(), *neko.power.lock().unwrap());
    let covered: Vec<bool> = displays.iter().map(|d| rest::is_covered(d.at, &windows)).collect();
    let any = covered.contains(&true);
    let (resting, loudness): (HashMap<String, Reason>, f32) = {
        let library = neko.library();
        let resting = displays.iter().zip(&covered).filter_map(|(d, c)| Some((d.id.clone(), rest::reason(library.playing, &library.settings, power, *c, any)?))).collect();
        (resting, if library.settings.sound { library.settings.volume } else { 0.0 })
    };
    for display in &displays { player::rest(&display.id, resting.contains_key(&display.id)); }
    let awake: Vec<&str> = displays.iter().map(|d| d.id.as_str()).filter(|id| !resting.contains_key(*id)).collect();
    player::hear(&awake, loudness);
    let mut last = neko.resting.lock().unwrap();
    let changed = *last != resting;
    *last = resting;
    changed
}

#[cfg(not(target_os = "android"))]
fn keep_watch(app: AppHandle) {
    std::thread::spawn(move || for look in 0u32.. {
        if look % LOOKS_PER_BATTERY_CHECK == 0 { *app.state::<Neko>().power.lock().unwrap() = rest::read_power(); }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let plugged_or_moved = player::displays() != *handle.state::<Neko>().displays.lock().unwrap();
            if plugged_or_moved { show_all(&handle); }
            player::stay_in_place();
            if look_around(&handle) || plugged_or_moved { announce(&handle); }
        });
        #[cfg(debug_assertions)]
        run_test_script(&app);
        std::thread::sleep(LOOK_AGAIN);
    });
}

/// Test builds only: runs `test.js` from the trial folder in the window, so tests can press real buttons.
#[cfg(all(debug_assertions, not(target_os = "android")))]
fn run_test_script(app: &AppHandle) {
    let neko = app.state::<Neko>();
    let file = neko.store.home.join("test.js");
    if !neko.is_trial { return }
    if std::fs::remove_file(neko.store.home.join("knock")).is_ok() { let _ = app.run_on_main_thread(player::knock_out_of_place); }
    if let (Some(window), Ok(script)) = (app.get_webview_window("main"), std::fs::read_to_string(&file)) {
        let _ = std::fs::remove_file(&file);
        let _ = window.eval(script);
    }
}

/// The window only exists while it is open. Closing it frees everything it used.
#[cfg(not(target_os = "android"))]
pub fn open_window(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(window) = app.get_webview_window("main") { let _ = window.unminimize(); let _ = window.show(); let _ = window.set_focus(); return }
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default()).title("Neko").inner_size(1260.0, 788.0).min_inner_size(1040.0, 700.0).center().transparent(true);
    #[cfg(target_os = "macos")]
    let window = window.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true).traffic_light_position(tauri::LogicalPosition::new(22.0, 28.0))
        .effects(tauri::utils::config::WindowEffectsConfig { effects: vec![tauri::window::Effect::HudWindow], state: Some(tauri::window::EffectState::Active), ..Default::default() });
    #[cfg(not(target_os = "macos"))]
    let window = window.decorations(false);
    if let Err(problem) = window.build() { eprintln!("Neko could not open its window: {problem}"); }
}

#[tauri::command]
fn state(neko: State<Neko>) -> View { neko.view() }

#[tauri::command]
async fn apply_android_wallpaper(app: AppHandle, file: String, name: String, kind: String, start: f64, end: f64, sound: bool, volume: f32) -> Result<bool, String> {
    let request = AndroidWallpaperRequest { file, name, kind, start, end, sound, volume };
    #[cfg(target_os = "android")]
    {
        return app.state::<AndroidWallpaper>().0
            .run_mobile_plugin_async::<AndroidApplyResult>("apply", request).await
            .map(|result| result.applied)
            .map_err(|problem| problem.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, request);
        Err("Android wallpaper previews are only available on Android.".into())
    }
}

#[tauri::command]
async fn pick_android_files(app: AppHandle) -> Result<Vec<String>, String> {
    #[cfg(target_os = "android")]
    {
        let picker = app.state::<AndroidMediaPicker>();
        return picker.0.run_mobile_plugin_async::<AndroidPickerResult>("pick", AndroidPickerRequest { multiple: true })
            .await.map(|result| result.files).map_err(|problem| problem.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err("The Android file picker is only available on Android.".into())
    }
}

#[tauri::command(async)]
fn bring_in_android_files(app: AppHandle, neko: State<Neko>, paths: Vec<String>) -> Result<files::Arrived, String> {
    #[cfg(target_os = "android")]
    {
        if paths.is_empty() { return Ok(files::Arrived::default()) }
        let root = app.path().cache_dir().map_err(|problem| problem.to_string())?.join("neko-import").canonicalize().map_err(|problem| problem.to_string())?;
        let mut sources = Vec::with_capacity(paths.len());
        let mut folders = Vec::with_capacity(paths.len());
        for path in paths {
            let source = PathBuf::from(path).canonicalize().map_err(|problem| problem.to_string())?;
            let folder = source.parent().ok_or("Invalid Android picker result")?;
            if folder.parent() != Some(root.as_path()) || !source.is_file() { return Err("Invalid Android picker result".into()) }
            folders.push(folder.to_path_buf());
            sources.push(source);
        }
        let arrived = files::bring_in_paths(&neko, sources);
        for folder in folders {
            if let Err(problem) = fs::remove_dir_all(&folder) { eprintln!("Neko could not clean up an imported file: {problem}"); }
        }
        return Ok(arrived);
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, neko, paths);
        Err("Android file imports are only available on Android.".into())
    }
}

#[tauri::command]
fn put(app: AppHandle, displays: Vec<String>, wallpaper: String) { change(&app, |l| { l.set(&displays, &wallpaper); l.welcomed = true; }) }

#[tauri::command]
fn play(app: AppHandle, playing: bool) { change(&app, |l| l.playing = playing) }

#[tauri::command]
fn like(app: AppHandle, id: String, liked: bool) { change(&app, |l| if let Some(w) = l.wallpapers.iter_mut().find(|w| w.id == id) { w.liked = liked }) }

#[tauri::command]
fn remove(app: AppHandle, id: String) { change(&app, |l| { l.remove(&id); }) }

/// Adds a new wallpaper, or replaces the one with the same id.
#[tauri::command]
fn keep(app: AppHandle, wallpaper: Wallpaper) {
    change(&app, |l| match l.wallpapers.iter_mut().find(|w| w.id == wallpaper.id) {
        Some(old) => *old = wallpaper,
        None if wallpaper.origin != Origin::Starter => l.wallpapers.insert(0, wallpaper),
        None => l.wallpapers.push(wallpaper),
    })
}

#[tauri::command]
fn set_settings(app: AppHandle, settings: Settings) -> Result<bool, String> {
    open_at_login(&app, settings.open_at_login);
    #[cfg(target_os = "android")]
    let notifications_allowed = app.state::<AndroidWallpaper>().0
        .run_mobile_plugin::<AndroidNotificationStatus>("setNotificationSettings", AndroidNotificationSettings::from(settings.notifications))
        .map(|status| status.allowed).map_err(|problem| problem.to_string())?;
    #[cfg(not(target_os = "android"))]
    let notifications_allowed = true;
    let gives_back = !settings.set_system_picture && app.state::<Neko>().library().settings.set_system_picture;
    if gives_back { put_back_system_pictures(&app); }
    change(&app, |l| l.settings = settings);
    Ok(notifications_allowed)
}

#[tauri::command]
fn android_notification_status(app: AppHandle) -> Result<bool, String> {
    #[cfg(target_os = "android")]
    {
        return app.state::<AndroidWallpaper>().0
            .run_mobile_plugin::<AndroidNotificationStatus>("notificationStatus", serde_json::Value::Null)
            .map(|status| status.allowed).map_err(|problem| problem.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err("Android notifications are only available on Android.".into())
    }
}

#[tauri::command]
fn open_android_notification_settings(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        return app.state::<AndroidWallpaper>().0
            .run_mobile_plugin::<serde_json::Value>("openNotificationSettings", serde_json::Value::Null)
            .map(|_| ()).map_err(|problem| problem.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err("Android notification settings are only available on Android.".into())
    }
}

#[tauri::command]
fn open_developer_repository(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        return app
            .state::<AndroidWallpaper>()
            .0
            .run_mobile_plugin::<serde_json::Value>(
                "openDeveloperRepository",
                serde_json::Value::Null,
            )
            .map(|_| ())
            .map_err(|problem| problem.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err("The developer repository can only be opened from Android.".into())
    }
}

#[tauri::command]
fn notify_android(app: AppHandle, event: String, name: String) -> Result<bool, String> {
    if !matches!(event.as_str(), "downloadDone" | "wallpaperProblem") { return Err("Unknown notification event.".into()) }
    #[cfg(target_os = "android")]
    {
        return app.state::<AndroidWallpaper>().0
            .run_mobile_plugin::<AndroidNotificationResult>("notify", AndroidNotificationRequest { event, name })
            .map(|result| result.sent).map_err(|problem| problem.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, event, name);
        Err("Android notifications are only available on Android.".into())
    }
}

/// Changes the sound straight away. While the slider is still moving nothing is written to disk.
#[tauri::command]
fn set_sound(app: AppHandle, sound: bool, volume: f32, is_final: bool) -> Result<(), String> {
    let edit = move |l: &mut Library| { l.settings.sound = sound; l.settings.volume = volume.clamp(0.0, 1.0); };
    if is_final {
        change(&app, edit);
    } else {
        edit(&mut app.state::<Neko>().library());
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || { look_around(&handle); });
    }
    #[cfg(target_os = "android")]
    app.state::<AndroidWallpaper>().0
        .run_mobile_plugin::<serde_json::Value>("setAudio", AndroidAudioRequest { sound, volume: volume.clamp(0.0, 1.0) })
        .map(|_| ())
        .map_err(|problem| problem.to_string())?;
    Ok(())
}

/// Gives every display the system wallpaper it had before Neko.
fn put_back_system_pictures(app: &AppHandle) {
    let before = std::mem::take(&mut app.state::<Neko>().library().before_neko);
    let _ = app.run_on_main_thread(move || for (display, picture) in before { player::set_system_picture(&display, std::path::Path::new(&picture)); });
}

#[cfg(not(target_os = "android"))]
fn open_at_login(app: &AppHandle, wanted: bool) {
    if app.state::<Neko>().is_trial || cfg!(debug_assertions) { return }
    let login = app.autolaunch();
    let result = if wanted { login.enable() } else if login.is_enabled().unwrap_or(false) { login.disable() } else { Ok(()) };
    if let Err(problem) = result { eprintln!("Neko could not change opening at login: {problem}"); }
}

#[cfg(target_os = "android")]
fn open_at_login(_: &AppHandle, _: bool) {}

fn start(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let trial = std::env::var_os("NEKO_HOME").map(PathBuf::from);
    let is_trial = trial.is_some();
    let store = Store::open(match trial { Some(home) => home, None => app.path().app_data_dir()? })?;
    app.asset_protocol_scope().allow_directory(store.home.join("files"), false)?;
    let mut library = store.load();
    if library.wallpapers.is_empty() && !library.welcomed {
        library.wallpapers = files::starters(&app.path().resource_dir()?.join("starters"), &store);
        store.save(&library)?;
    }
    files::sweep(&store, &library);
    let wants_login = library.settings.open_at_login;
    #[cfg(not(target_os = "android"))]
    let welcomed = library.welcomed;
    app.manage(Neko { store, library: Mutex::new(library), displays: Mutex::default(), resting: Mutex::default(), power: Mutex::default(), is_trial });

    let handle = app.handle();
    #[cfg(target_os = "android")]
    {
        let notifications = handle.state::<Neko>().library().settings.notifications;
        if let Err(problem) = handle.state::<AndroidWallpaper>().0
            .run_mobile_plugin::<AndroidNotificationStatus>("setNotificationSettings", AndroidNotificationSettings::from(notifications))
        {
            eprintln!("Neko could not restore notification settings: {problem}");
        }
    }
    open_at_login(handle, wants_login);
    #[cfg(not(target_os = "android"))]
    tray::build(handle)?;
    show_all(handle);
    #[cfg(not(target_os = "android"))]
    keep_watch(handle.clone());
    #[cfg(not(target_os = "android"))]
    {
        let opened_by_the_system = std::env::args().any(|a| a == "--quiet");
        if opened_by_the_system && welcomed {
            #[cfg(target_os = "macos")]
            let _ = handle.set_activation_policy(tauri::ActivationPolicy::Accessory);
        } else {
            open_window(handle);
        }
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());
    // A trial copy may run beside the real one.
    #[cfg(not(target_os = "android"))]
    let builder = if std::env::var_os("NEKO_HOME").is_none() { builder.plugin(tauri_plugin_single_instance::init(|app, _, _| open_window(app))) } else { builder };
    #[cfg(not(target_os = "android"))]
    let builder = builder.plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--quiet"])));
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(tauri::plugin::Builder::<tauri::Wry, ()>::new("wallpaper")
            .setup(|app, api| {
                let handle = api.register_android_plugin("app.neko.live", "WallpaperPlugin")?;
                app.manage(AndroidWallpaper(handle));
                Ok(())
            })
            .build())
        .plugin(tauri::plugin::Builder::<tauri::Wry, ()>::new("media-picker")
            .setup(|app, api| {
                let handle = api.register_android_plugin("app.neko.live", "MediaPickerPlugin")?;
                app.manage(AndroidMediaPicker(handle));
                Ok(())
            })
            .build());
    builder
        .invoke_handler(tauri::generate_handler![state, apply_android_wallpaper, android_notification_status, open_android_notification_settings, open_developer_repository, notify_android, pick_android_files, bring_in_android_files, put, play, like, remove, keep, set_settings, set_sound, files::bring_in, files::save_still, files::save_still_android, online::search, online::video_of, online::fetch])
        .setup(start)
        .build(tauri::generate_context!())
        .expect("Neko could not start")
        .run(|_app, event| match event {
            RunEvent::ExitRequested { code: None, api, .. } => {
                #[cfg(not(target_os = "android"))]
                api.prevent_exit();
                #[cfg(target_os = "android")]
                let _ = api;
                #[cfg(target_os = "macos")]
                let _ = _app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => open_window(_app),
            _ => {}
        });
}
