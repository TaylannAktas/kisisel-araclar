//! Otomatik güncelleme: açılışta ve sonra 6 saatte bir GitHub'daki
//! latest.json'a bakar, yeni sürüm varsa indirir, kurar ve yeniden başlar.
//! Görev durumu diske yazıldığı için çalışan sayaç yeniden açılışta sürer.

use std::{thread, time::Duration};

use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt as _;
use tauri_plugin_updater::UpdaterExt as _;

const INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

pub fn spawn(app: AppHandle) {
    // Geliştirme sırasında (tauri dev) yayındaki sürüme güncellenmesin.
    if cfg!(debug_assertions) {
        return;
    }
    thread::spawn(move || loop {
        if let Err(e) = tauri::async_runtime::block_on(check(&app)) {
            eprintln!("güncelleme denetlenemedi: {e}");
        }
        thread::sleep(INTERVAL);
    });
}

async fn check(app: &AppHandle) -> tauri_plugin_updater::Result<()> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };
    let _ = app
        .notification()
        .builder()
        .title("Görevler güncelleniyor")
        .body(format!(
            "{} sürümü kuruluyor. Uygulama birkaç saniye içinde yeniden açılacak, görevlerin olduğu gibi kalır.",
            update.version
        ))
        .show();
    update.download_and_install(|_, _| {}, || {}).await?;
    app.restart();
}
