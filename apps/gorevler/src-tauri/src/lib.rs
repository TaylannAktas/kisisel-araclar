mod state;
mod taskbar;
mod updater;

use std::{
    fs,
    io::Write,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};

use state::{Action, AppState, PillPos, Side, TabPos, Task};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_notification::NotificationExt as _;

/// Pencerelerin etrafında gölge için bırakılan saydam boşluk (mantıksal piksel).
const PAD: f64 = 16.0;
const PANEL_W: f64 = 380.0;
const PANEL_MAX_H: f64 = 640.0;
const TAB_W: f64 = 52.0;
const TAB_H: f64 = 116.0;
const PILL_W: f64 = 272.0;
const PILL_H: f64 = 44.0;
/// Panelin ve kartın ekran kenarına uzaklığı.
const MARGIN: f64 = 24.0;
/// Kart görev çubuğundayken pencerenin yatay boşluğu ve bildirim alanına
/// uzaklığı. Windows 11'de gizli simgeler okunun (^) bir kısmı bildirim
/// alanının dışında kaldığı için bu pay geniş tutuldu.
const TASKBAR_PAD: f64 = 4.0;
const TRAY_GAP: f64 = 36.0;

struct Store {
    state: Mutex<AppState>,
    dir: PathBuf,
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn write_atomic(path: &PathBuf, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(tmp, path)
}

impl Store {
    fn load(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("state.json");
        let state = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<AppState>(&b).ok())
            .unwrap_or_else(|| AppState::new(today()));
        Self { state: Mutex::new(state), dir }
    }

    fn save(&self, s: &AppState) {
        if let Ok(json) = serde_json::to_vec_pretty(s) {
            if let Err(e) = write_atomic(&self.dir.join("state.json"), &json) {
                eprintln!("görevler kaydedilemedi: {e}");
            }
        }
    }

    /// Biten görevleri günlere göre geçmiş dosyasına ekler.
    fn archive(&self, day: &str, done: &[Task]) {
        if done.is_empty() {
            return;
        }
        let path = self.dir.join("history.json");
        let mut history: serde_json::Map<String, serde_json::Value> = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let entry = history
            .entry(day.to_string())
            .or_insert_with(|| serde_json::Value::Array(vec![]));
        if let serde_json::Value::Array(list) = entry {
            for t in done {
                if let Ok(v) = serde_json::to_value(t) {
                    list.push(v);
                }
            }
        }
        if let Ok(json) = serde_json::to_vec_pretty(&history) {
            let _ = write_atomic(&path, &json);
        }
    }
}

/// Durumu kaydeder, tüm pencerelere yollar ve pencerelerin görünürlüğünü günceller.
fn publish(app: &AppHandle, s: &AppState) {
    app.state::<Store>().save(s);
    let _ = app.emit("state", s);
    sync_windows(app, s);
}

fn sync_windows(app: &AppHandle, s: &AppState) {
    let show = |label: &str, visible: bool, focus: bool| {
        if let Some(w) = app.get_webview_window(label) {
            let is_visible = w.is_visible().unwrap_or(false);
            if visible && !is_visible {
                let _ = w.show();
                if focus {
                    let _ = w.set_focus();
                }
            } else if !visible && is_visible {
                let _ = w.hide();
            }
        }
    };
    show("panel", s.panel_open, true);
    show("tab", !s.panel_open, false);
    show("pill", s.current().is_some(), false);
}

fn mutate(app: &AppHandle, f: impl FnOnce(&mut AppState)) -> AppState {
    let store = app.state::<Store>();
    let snapshot = {
        let mut s = store.state.lock().unwrap();
        f(&mut s);
        s.clone()
    };
    publish(app, &snapshot);
    snapshot
}

#[tauri::command]
fn get_state(app: AppHandle) -> AppState {
    app.state::<Store>().state.lock().unwrap().clone()
}

#[tauri::command]
fn act(app: AppHandle, action: Action) -> AppState {
    let now = now_ms();
    mutate(&app, |s| s.apply(action, now, || uuid::Uuid::new_v4().to_string()))
}

fn set_panel_open(app: &AppHandle, open: bool) {
    mutate(app, |s| s.panel_open = open);
}

fn build_window(app: &AppHandle, label: &str, w: f64, h: f64) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title("Görevler")
        .inner_size(w, h)
        .min_inner_size(w, h)
        .max_inner_size(w, h)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        // Linux'ta yeniden boyutlandırılamayan pencereler en az 200 px oluyor
        // (tauri-apps/tao#561). Boyut zaten min/max ile sabitleniyor.
        .resizable(cfg!(target_os = "linux"))
        .maximizable(false)
        .minimizable(false)
        .visible(false)
        .focused(false)
        .visible_on_all_workspaces(true)
        .disable_drag_drop_handler()
        // Fareyle gezinme sesleri tıklama beklemeden çalabilsin (WebView2).
        // wry'nin varsayılan argümanları bu çağrıyla ezildiği için tekrar yazılıyor.
        // Bütün pencereler aynı argümanı kullanmalı (ortak veri klasörü).
        .additional_browser_args(
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required",
        )
        .build()
}

/// Pencere boyutunu sabitler. Linux'ta WebKitGTK pencereleri 200 pikselden
/// küçük tutulmak istendiğinde büyüdüğü için alt ve üst sınır da veriliyor.
fn fix_size(w: &WebviewWindow, width: f64, height: f64) {
    let size = Size::Logical(LogicalSize::new(width, height));
    let _ = w.set_min_size(Some(size));
    let _ = w.set_max_size(Some(size));
    let _ = w.set_size(size);
}

/// Pencerelerin yerleştiği ekran: panelin bulunduğu ekran, yoksa ana ekran.
fn work_monitor(app: &AppHandle) -> Option<tauri::Monitor> {
    app.get_webview_window("panel")
        .and_then(|p| p.current_monitor().ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())
}

/// Kenar kartı penceresinin boyutu (mantıksal). Gölge payı yalnızca ekrana
/// bakan tarafta ve üstte/altta.
const TAB_WIN: (f64, f64) = (TAB_W + PAD, TAB_H + 2.0 * PAD);

/// Kenar kartı penceresinin sol üst köşesi (fiziksel piksel).
fn tab_origin(monitor: &tauri::Monitor, tp: TabPos) -> PhysicalPosition<i32> {
    let sf = monitor.scale_factor();
    let area = monitor.work_area();
    let (ax, ay) = (area.position.x as f64, area.position.y as f64);
    let ah = area.size.height as f64 / sf;
    let (ww, wh) = TAB_WIN;
    let x = match tp.side {
        Side::Left => ax,
        Side::Right => ax + area.size.width as f64 - ww * sf,
    };
    let y = ay + (tp.y * ah - wh / 2.0) * sf;
    PhysicalPosition::new(x.round() as i32, y.round() as i32)
}

/// İmlecin yerinden kenar kartının konumunu hesaplar: ekranın hangi
/// yarısındaysa o kenar, dikeyde de kart ekrandan taşmayacak şekilde.
/// `grab_y`: kartın tutulduğu nokta, pencerenin üstünden (mantıksal).
fn tab_pos_at(monitor: &tauri::Monitor, cursor: PhysicalPosition<f64>, grab_y: f64) -> TabPos {
    let sf = monitor.scale_factor();
    let area = monitor.work_area();
    let (ax, ay) = (area.position.x as f64, area.position.y as f64);
    let (aw, ah) = (area.size.width as f64, area.size.height as f64 / sf);
    let side = if cursor.x < ax + aw / 2.0 { Side::Left } else { Side::Right };
    let half = TAB_WIN.1 / 2.0;
    let center = (cursor.y - ay) / sf - grab_y + half;
    let y = center.clamp(half, (ah - half).max(half)) / ah;
    TabPos { side, y }
}

/// Kenar kartı sürüklenirken her imleç hareketinde çağrılır; kartı imlece
/// göre taşır ve yapıştığı kenarı döndürür. Bırakınca (`drop`) yeri kaydedilir
/// ve panel de o kenara taşınır.
#[tauri::command]
fn tab_drag(app: AppHandle, grab_y: f64, drop: bool) -> Side {
    let (Some(w), Some(monitor), Ok(cursor)) =
        (app.get_webview_window("tab"), work_monitor(&app), app.cursor_position())
    else {
        return Side::Right;
    };
    let tp = tab_pos_at(&monitor, cursor, grab_y);
    let _ = w.set_position(tab_origin(&monitor, tp));
    if drop {
        mutate(&app, |s| s.tab = tp);
        place_windows(&app);
    }
    tp.side
}

/// Pencereleri yerleştirir: aktif görev kartı görev çubuğunda (ya da sağ alt
/// köşede), kenar kartı kaydedilen yerinde, panel de kenar kartının tarafında.
fn place_windows(app: &AppHandle) {
    let Some(panel) = app.get_webview_window("panel") else { return };
    let Some(monitor) = work_monitor(app) else { return };
    let tab = app.state::<Store>().state.lock().unwrap().tab;
    let sf = monitor.scale_factor();
    let area = monitor.work_area();
    let (ax, ay) = (area.position.x as f64, area.position.y as f64);
    let (aw, ah) = (area.size.width as f64 / sf, area.size.height as f64 / sf);
    let right = ax + aw * sf;
    let bottom = ay + ah * sf;
    let pos = |x: f64, y: f64| PhysicalPosition::new(x.round() as i32, y.round() as i32);

    let spot = place_pill(app, &monitor);

    // Panel: kart ekranın köşesindeyse onun üstünde kalacak şekilde,
    // küçük ekranlarda kısalır.
    let reserved_bottom = if spot == PillSpot::Corner { MARGIN + PILL_H + 16.0 } else { MARGIN };
    let panel_h = (ah - reserved_bottom - MARGIN).clamp(360.0, PANEL_MAX_H);
    let (pw, ph) = (PANEL_W + 2.0 * PAD, panel_h + 2.0 * PAD);
    fix_size(&panel, pw, ph);
    let panel_x = match tab.side {
        Side::Left => ax + (MARGIN - PAD) * sf,
        Side::Right => right - (pw + MARGIN - PAD) * sf,
    };
    let _ = panel.set_position(pos(panel_x, bottom - (reserved_bottom + panel_h + PAD) * sf));

    if let Some(w) = app.get_webview_window("tab") {
        fix_size(&w, TAB_WIN.0, TAB_WIN.1);
        let _ = w.set_position(tab_origin(&monitor, tab));
    }
}

/// Aktif görev kartının durduğu yer.
#[derive(Clone, Copy, PartialEq)]
enum PillSpot {
    /// Görev çubuğunun içinde, bildirim alanının hemen solunda.
    Taskbar,
    /// Çalışma alanının sağ alt köşesinde.
    Corner,
    /// Kullanıcının sürükleyip bıraktığı yerde.
    Free,
}

/// Elle taşınan kartın penceresi, gölge payıyla (mantıksal).
const PILL_WIN: (f64, f64) = (PILL_W + 2.0 * PAD, PILL_H + 2.0 * PAD);

/// Kart sürüklenirken saniyelik yerleştirme onu eski yerine çekmesin diye.
static PILL_DRAGGING: AtomicBool = AtomicBool::new(false);

/// Fiziksel noktayı içeren ekran.
fn monitor_at(app: &AppHandle, x: f64, y: f64) -> Option<tauri::Monitor> {
    app.available_monitors().ok()?.into_iter().find(|m| {
        let (p, s) = (m.position(), m.size());
        let (l, t) = (p.x as f64, p.y as f64);
        x >= l && x < l + s.width as f64 && y >= t && y < t + s.height as f64
    })
}

/// Elle taşınan kartın ortasını kart ekrandan taşmayacak şekilde sınırlar;
/// sınırlanmış ortayı ve pencerenin sol üst köşesini döndürür (fiziksel).
/// Görev çubuğunun üstü de serbest, kart oraya da bırakılabilir.
fn free_pill_origin(monitor: &tauri::Monitor, cx: f64, cy: f64) -> (PillPos, PhysicalPosition<i32>) {
    let sf = monitor.scale_factor();
    let (p, s) = (monitor.position(), monitor.size());
    let (l, t) = (p.x as f64, p.y as f64);
    let (r, b) = (l + s.width as f64, t + s.height as f64);
    let (hw, hh) = (PILL_W / 2.0 * sf, PILL_H / 2.0 * sf);
    let cx = cx.clamp(l + hw, (r - hw).max(l + hw));
    let cy = cy.clamp(t + hh, (b - hh).max(t + hh));
    let (ww, wh) = PILL_WIN;
    let origin = PhysicalPosition::new(
        (cx - ww / 2.0 * sf).round() as i32,
        (cy - wh / 2.0 * sf).round() as i32,
    );
    (PillPos { x: cx.round() as i32, y: cy.round() as i32 }, origin)
}

/// Aktif görev kartı sürüklenirken her imleç hareketinde çağrılır ve kartı
/// imlece göre taşır. `grab_x`, `grab_y`: tutulan noktanın kartın ortasına
/// uzaklığı (mantıksal). Bırakınca (`drop`) yeri kaydedilir.
#[tauri::command]
fn pill_drag(app: AppHandle, grab_x: f64, grab_y: f64, drop: bool) {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|c| Some((c, monitor_at(&app, c.x, c.y).or_else(|| work_monitor(&app))?)));
    if let (Some(w), Some((cursor, monitor))) = (app.get_webview_window("pill"), monitor) {
        let sf = monitor.scale_factor();
        // Görev çubuğundaki pencere daha dar ve çubuk yüksekliğinde; ilk
        // harekette serbest kartın boyutuna geçer. Kart pencerenin ortasında
        // durduğu için imlecin altında kalır.
        if !PILL_DRAGGING.swap(true, Ordering::SeqCst) {
            fix_size(&w, PILL_WIN.0, PILL_WIN.1);
        }
        let (pp, origin) = free_pill_origin(&monitor, cursor.x - grab_x * sf, cursor.y - grab_y * sf);
        let _ = w.set_position(origin);
        if drop {
            mutate(&app, |s| s.pill = Some(pp));
        }
    }
    if drop {
        PILL_DRAGGING.store(false, Ordering::SeqCst);
        place_windows(&app);
    }
}

/// Aktif görev kartını yerleştirir. Elle taşındıysa ve o yer hâlâ bir
/// ekranın içindeyse orada durur. Değilse görev çubuğu bu ekranın altındaysa
/// çubuğun içinde, bildirim alanının hemen solunda; o da değilse (ya da
/// Linux'ta) çalışma alanının sağ alt köşesinde.
/// Yer değişmediyse pencereye dokunmaz, bu yüzden sık çağrılabilir.
fn place_pill(app: &AppHandle, monitor: &tauri::Monitor) -> PillSpot {
    static LAST: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);
    let Some(w) = app.get_webview_window("pill") else { return PillSpot::Corner };
    let sf = monitor.scale_factor();
    let area = monitor.work_area();
    let (ax, ay) = (area.position.x, area.position.y);
    let (right, bottom) = (ax + area.size.width as i32, ay + area.size.height as i32);
    let (mx, mw) = (monitor.position().x, monitor.size().width as i32);

    // Kaydedilen yerin ekranı çıkarıldıysa kart görev çubuğuna döner ama
    // kayıt silinmez; ekran geri takılınca eski yerine gider.
    let saved = app.state::<Store>().state.lock().unwrap().pill;
    let free = saved.and_then(|p| {
        let (x, y) = (p.x as f64, p.y as f64);
        monitor_at(app, x, y).map(|m| free_pill_origin(&m, x, y).1)
    });

    let bar = taskbar::find().filter(|b| {
        b.right - b.left > b.bottom - b.top // yatay
            && (b.top - bottom).abs() <= 2 // çalışma alanının hemen altında
            && b.left <= mx + 2
            && b.right >= mx + mw - 2
    });

    // Boyut mantıksal, konum fiziksel piksel.
    let (spot, x, y, ww, wh) = match (free, bar) {
        (Some(o), _) => (PillSpot::Free, o.x, o.y, PILL_WIN.0, PILL_WIN.1),
        (None, Some(b)) => {
            let ww = PILL_W + 2.0 * TASKBAR_PAD;
            let wh = ((b.bottom - b.top) as f64 / sf).max(PILL_H);
            let x = b.tray_left as f64 - (TRAY_GAP + ww) * sf;
            (PillSpot::Taskbar, x.round() as i32, b.top, ww, wh)
        }
        (None, None) => {
            let (ww, wh) = PILL_WIN;
            let x = right as f64 - (ww + MARGIN - PAD) * sf;
            let y = bottom as f64 - (wh + MARGIN - PAD) * sf;
            (PillSpot::Corner, x.round() as i32, y.round() as i32, ww, wh)
        }
    };

    let key = (x, y, ww.round() as i32, wh.round() as i32);
    let mut last = LAST.lock().unwrap();
    // Sürükleme pencereyi buradan habersiz taşıdığı için o sırada LAST
    // sıfırlanır; bırakılınca kart yine kaydedilen yerine konur.
    if PILL_DRAGGING.load(Ordering::SeqCst) {
        *last = None;
    } else if *last != Some(key) {
        fix_size(&w, ww, wh);
        let _ = w.set_position(PhysicalPosition::new(x, y));
        *last = Some(key);
    }
    spot
}

/// Kartın yerini (görev çubuğu kayması, tepsiye simge eklenmesi) ve en üstte
/// kalmasını korur. Görev çubuğuna tıklanınca çubuk kartın üstüne çıktığı
/// için kart çubuğun üstündeyse yeniden öne alınır.
fn keep_pill(app: &AppHandle) {
    if PILL_DRAGGING.load(Ordering::SeqCst) {
        return;
    }
    let Some(w) = app.get_webview_window("pill") else { return };
    if !w.is_visible().unwrap_or(false) {
        return;
    }
    let monitor = w
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(m) = monitor else { return };
    let on_bar = match place_pill(app, &m) {
        PillSpot::Taskbar => true,
        PillSpot::Corner => false,
        PillSpot::Free => match (taskbar::find(), w.outer_position(), w.outer_size()) {
            (Some(b), Ok(p), Ok(s)) => {
                p.x < b.right
                    && p.x + s.width as i32 > b.left
                    && p.y < b.bottom
                    && p.y + s.height as i32 > b.top
            }
            _ => false,
        },
    };
    if on_bar {
        taskbar::raise(&w);
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "toggle", "Paneli aç / kapat", true, None::<&str>)?;
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "Bilgisayar açılınca başlat",
        true,
        autostart_on,
        None::<&str>,
    )?;
    let pill_reset = MenuItem::with_id(
        app,
        "pill_reset",
        "Sayaç kartını görev çubuğuna geri al",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Çıkış", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&toggle, &pill_reset, &autostart, &PredefinedMenuItem::separator(app)?, &quit],
    )?;
    let autostart_item = autostart.clone();

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Görevler")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "toggle" => {
                let open = app.state::<Store>().state.lock().unwrap().panel_open;
                set_panel_open(app, !open);
            }
            "pill_reset" => {
                mutate(app, |s| s.pill = None);
                place_windows(app);
            }
            "autostart" => {
                let al = app.autolaunch();
                let enabled = al.is_enabled().unwrap_or(false);
                let _ = if enabled { al.disable() } else { al.enable() };
                let _ = autostart_item.set_checked(al.is_enabled().unwrap_or(false));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let open = app.state::<Store>().state.lock().unwrap().panel_open;
                set_panel_open(app, !open);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Her saniye: gün değişimini ve süresi dolan görevleri kontrol eder.
fn spawn_ticker(app: AppHandle) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(1));
        let store = app.state::<Store>();
        let now = now_ms();
        let (changed, expired, archived, snapshot) = {
            let mut s = store.state.lock().unwrap();
            let archived = s.roll_over(&today(), now);
            let expired = s.tick(now);
            let changed = archived.is_some() || !expired.is_empty();
            (changed, expired, archived, s.clone())
        };
        if let Some((day, done)) = archived {
            store.archive(&day, &done);
        }
        for t in &expired {
            let _ = app
                .notification()
                .builder()
                .title("Süre doldu")
                .body(format!("{}: ayırdığın süre bitti. 5 dakika ekleyebilir ya da görevi bitirebilirsin.", t.title))
                .show();
        }
        if changed {
            publish(&app, &snapshot);
        }
        keep_pill(&app);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            set_panel_open(app, true);
        }));
    }

    builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let dir = app.path().app_data_dir()?;
            let store = Store::load(dir);
            // Uygulama kapalıyken gün değiştiyse açılışta aktar.
            let (archived, snapshot) = {
                let mut s = store.state.lock().unwrap();
                let archived = s.roll_over(&today(), now_ms());
                s.tick(now_ms());
                (archived, s.clone())
            };
            if let Some((day, done)) = archived {
                store.archive(&day, &done);
            }
            store.save(&snapshot);
            app.manage(store);

            build_window(&handle, "panel", PANEL_W + 2.0 * PAD, PANEL_MAX_H + 2.0 * PAD)?;
            build_window(&handle, "tab", TAB_W + PAD, TAB_H + 2.0 * PAD)?;
            build_window(&handle, "pill", PILL_W + 2.0 * PAD, PILL_H + 2.0 * PAD)?;
            place_windows(&handle);
            build_tray(&handle)?;

            let snapshot = handle.state::<Store>().state.lock().unwrap().clone();
            sync_windows(&handle, &snapshot);
            updater::spawn(handle.clone());
            spawn_ticker(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_state, act, tab_drag, pill_drag])
        .run(tauri::generate_context!())
        .expect("Görevler başlatılamadı");
}
