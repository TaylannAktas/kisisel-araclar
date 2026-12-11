# Görevler

Ekranın sağ kenarında duran, süreli bir günlük görev paneli. Görevlerine süre ver, başlat, durdur, bitir. O an hangi görevde olduğun sağ alt köşede her zaman görünür.

## Özellikler

- **Kenar kartı:** Panel kapalıyken ekranın kenarında küçük bir kart durur, tıklayınca panel açılır. Kartı sürükleyerek sağ ya da sol kenarda istediğin yüksekliğe taşıyabilirsin; panel de o kenardan açılır.
- **Süreli görevler:** Her göreve 1 dakikadan 10 saate kadar süre verilir. Aynı anda yalnızca bir görev çalışır.
- **Aktif görev kartı:** Çalışılan görevin adı ve kalan süresi Windows'ta görev çubuğunda, saatin hemen solunda görünür (görev çubuğu altta değilse ve Linux'ta sağ alt köşede). Buradan durdurup devam ettirebilir ya da bitirebilirsin. Sayaç sürenin yarısında sarıya döner, sona yaklaştıkça kırmızılaşır. Kartı sürükleyerek ekranda istediğin yere taşıyabilirsin, yeri hatırlanır; tepsi menüsündeki "Sayaç kartını görev çubuğuna geri al" ile eski yerine döner.
- **Otomatik güncelleme:** Uygulama açılışta ve 6 saatte bir yeni sürüme bakar, varsa kurup yeniden açılır. Görevler ve çalışan sayaç olduğu gibi kalır. Linux'ta yalnızca AppImage sürümü kendini günceller, `.deb` elle güncellenir.
- **Süre dolunca:** Sistem bildirimi gelir, görev turuncuya döner. İstersen 5 dakika ekleyip devam edersin.
- **Ertesi güne aktarma:** Bitmeyen görevler kalan süreleriyle ertesi güne "Dünden" etiketiyle aktarılır. Bitenler günlük geçmişe yazılır.
- **Düzenleme ve sıralama:** Görevlerin adını, açıklamasını ve süresini değiştirebilir, sürükleyerek ya da Alt+↑/↓ ile sıralarını değiştirebilirsin.
- **Açık ve koyu tema:** Başlangıçta sistem temasını izler, panelden değiştirilebilir.
- **Tepsi simgesi:** Paneli açıp kapatma, bilgisayar açılınca başlatma ve çıkış.

## Kısayollar

| Nerede | Tuş | Ne yapar |
|---|---|---|
| Görev seçiliyken | Alt+↑ / Alt+↓ | Görevi yukarı / aşağı taşır |
| Düzenleme ekranında | Esc | Listeye döner |
| Görev adında | Enter | Kaydeder |
| Açıklamada | Ctrl+Enter | Kaydeder |

## Veriler nerede?

Her şey bilgisayarında, uygulama verisi klasöründe durur:

- Windows: `%APPDATA%\com.taylannaktas.gorevler\`
- Linux: `~/.local/share/com.taylannaktas.gorevler/`

`state.json` bugünkü listeyi, `history.json` geçmiş günlerde biten görevleri tutar.

Sayaç kalan süre olarak değil, zaman damgalarıyla saklanır (`elapsedMs` + `startedAt`). Uygulama kapalıyken de doğru çalışır ve ileride cihazlar arası senkronizasyona hazırdır.

## Linux notları

- Wayland, uygulamaların pencere konumunu belirlemesine izin vermediği için uygulama kendini XWayland üzerinden açar (`GDK_BACKEND=x11`). Panelin sağ kenara yerleşmesi bu sayede çalışır.
- NVIDIA kartlarda boş pencere sorununu önlemek için `WEBKIT_DISABLE_DMABUF_RENDERER=1` ayarlanır.
- Saydam köşelerin düzgün görünmesi için masaüstü ortamında bir compositor açık olmalı (GNOME ve KDE'de varsayılan olarak açık).
- Tepsi simgesi için `libayatana-appindicator3-1` gerekir. `.deb` paketi bunu otomatik kurar.

## Geliştirme

Gerekenler: Node 22+, pnpm, Rust (stable). Linux'ta ayrıca Tauri'nin [sistem bağımlılıkları](https://v2.tauri.app/start/prerequisites/).

```bash
cd apps/gorevler
pnpm install
pnpm tauri dev        # geliştirme modunda çalıştır
pnpm check            # TypeScript / Svelte kontrolü
cargo test --manifest-path src-tauri/Cargo.toml --lib   # görev mantığı testleri
pnpm tauri build      # kurulum dosyalarını üret (imza anahtarı gerekir, aşağıya bak)
```

`pnpm tauri build` güncelleme dosyalarını da imzaladığı için `TAURI_SIGNING_PRIVATE_KEY` ortam değişkeni ister. Anahtarın yoksa imzasız derlemek için:

```bash
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

Kod yapısı:

- `src-tauri/src/state.rs`: Görev modeli ve tüm durum değişiklikleri (testleri de burada).
- `src-tauri/src/lib.rs`: Pencereler, tepsi, kayıt, gün devri ve bildirimler.
- `src-tauri/src/taskbar.rs`: Windows görev çubuğunun yerini bulur, kartı onun üstünde tutar.
- `src-tauri/src/updater.rs`: Otomatik güncelleme denetimi.
- `src/lib/Panel.svelte`, `Tab.svelte`, `Pill.svelte`: Üç pencerenin arayüzü.

## Sürüm yayınlamak

`package.json`, `src-tauri/Cargo.toml` ve `src-tauri/tauri.conf.json` içindeki sürümü güncelle, `CHANGELOG.md`'ye not ekle, sonra:

```bash
git tag gorevler-v0.2.0
git push origin gorevler-v0.2.0
```

İş akışı kurulum dosyalarını yeni Release'e ekler, ardından o sürümün `latest.json` dosyasını `gorevler-guncel` adlı sabit Release'e kopyalar. Kurulu uygulamalar güncellemeyi oradan okur (`tauri.conf.json` → `plugins.updater.endpoints`).

Güncelleme dosyaları imzalanır. Özel anahtar repoda değil, GitHub'da `TAURI_SIGNING_PRIVATE_KEY` gizli değişkeninde durur (parolasız). Açık anahtarı `tauri.conf.json` içinde. Özel anahtar kaybolursa kurulu uygulamalar yeni sürümleri kabul etmez; yeni anahtarla çıkan sürümü herkesin bir kez elle kurması gerekir.
