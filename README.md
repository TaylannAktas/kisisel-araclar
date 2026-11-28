# Kişisel araçlar

Günlük işlerim için kendime yaptığım küçük uygulamalar. Her uygulama `apps/` altında kendi klasöründe, birbirinden bağımsız durur ve kendi sürümüyle yayınlanır.

| Uygulama | Ne işe yarar | Platform | İndir |
|---|---|---|---|
| [Görevler](apps/gorevler) | Ekranın sağ kenarında duran, süreli günlük görev paneli | Windows, Linux | [Son sürüm](https://github.com/TaylannAktas/kisisel-araclar/releases?q=gorevler&expanded=true) |

## Yapı

```
apps/
  gorevler/            Tauri 2 + Svelte masaüstü uygulaması
.github/workflows/
  gorevler.yml         gorevler-v* etiketiyle Görevler'i derleyip yayınlar
```

## Yeni bir sürüm yayınlamak

Her uygulamanın sürümü ayrı tutulur. Etiketin başında uygulamanın klasör adı yer alır:

```bash
git tag gorevler-v0.2.0
git push origin gorevler-v0.2.0
```

GitHub Actions yalnızca o uygulamayı derler ve kurulum dosyalarını yeni bir Release'e ekler.

## Yeni bir uygulama eklemek

1. `apps/<uygulama-adi>/` klasörünü oluştur.
2. `.github/workflows/<uygulama-adi>.yml` iş akışını ekle, `<uygulama-adi>-v*` etiketleriyle tetiklensin.
3. Bu dosyadaki tabloya bir satır ekle.
