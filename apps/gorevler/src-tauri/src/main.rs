// Windows'ta release sürümünde ek konsol penceresi açılmasını engeller.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    linux_env();
    gorevler_lib::run()
}

/// Linux'ta panelin ekranın sağ kenarına yerleşebilmesi için uygulamayı XWayland
/// üzerinden açar (Wayland, uygulamaların pencere konumunu belirlemesine izin vermiyor).
/// NVIDIA ekran kartlarında WebKitGTK'nin boş pencere göstermesini de önler.
#[cfg(target_os = "linux")]
fn linux_env() {
    let set_default = |key: &str, val: &str| {
        if std::env::var_os(key).is_none() {
            // SAFETY: Program başlarken, başka iş parçacığı yokken çağrılıyor.
            unsafe { std::env::set_var(key, val) };
        }
    };
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        set_default("GDK_BACKEND", "x11");
    }
    set_default("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
}
