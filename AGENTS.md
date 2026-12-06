# AGENTS.md — Armor Horizon (Rust-first)

Bu dosya depodaki her yapay zekâ ajanı (Codex, Antigravity veya başka) için bağlayıcıdır.
Çelişki olursa bu dosya ve `rfc/ADR-002.md` esas alınır. Anayasa ve `PLAYER_EXPECTATIONS.md` ajanlar tarafından doğrudan değiştirilmez (§7).

## 1. Proje ve yön
- Armor Horizon: çevrimiçi kombine silah savaş oyunu. Otorite sunucudadır. İstemci yalnızca girdi gönderir ve görüntü alır.
- Karar (ADR-002, insan talebi ile kabul): **Rust-first, tek otorite.** Yeni kod Rust'tır. Legacy JS/Node ve GDScript, `docs/MIGRATION.md` kapılarını geçince silinir.

## 2. Rust-first politikası
| Yol | Durum |
|---|---|
| `crates/**`, `xtask/` | Zorunlu Rust. Yeni mantık yalnızca burada yazılır |
| `data/**/*.json` | Veri sözleşmesi (schemaVersion 2.0). Şema `crates/content` içindedir |
| `public/` (HTML, CSS, JS) | Geçici istisna. Faz 4'e kadar yalnızca görüntü ve girdi. Oyun mantığı JS'e yazılmaz |
| `src/` (Node sunucu ve JS sim) | Legacy. Yalnızca bakım ve silme. Yeni özellik yasak |
| `*.gd`, `*.tscn`, `*.tres`, `project.godot` | Legacy Godot. Faz 3 (gdext) kararına kadar yalnızca bakım |
| `*.md`, `*.toml`, `*.yml`, `*.ps1` | Belge ve yapılandırma. İstisna |

Yeni dil, çatı veya bağımlılık eklemek ADR gerektirir. Açık kaynaklı ve ücretsiz kütüphane kabul edilir; her biri `docs/DEPENDENCIES` yerine bu dosyanın §8 tablosuna işlenir.

## 3. Kod kuralları (üretim kodu: `crates/*/src`)
1. `unsafe` yasak. Tek istisna: `crates/ballistics/src/ffi.rs` içindeki `#[no_mangle]` dışa aktarımları (`unsafe` bloğu yok).
2. `unwrap()`, `expect(`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `dbg!`, `#[ignore]` yasak. Hatalar `Result` veya kapalı sonuçla taşınır.
3. `TODO`, `FIXME`, `stub`, `mock` sözcükleri üretim kodunda yasak. Eksik iş `docs/MIGRATION.md` ve `HANDOFF.md`'de yazılır.
4. Rastgelelik yalnızca `sim::Lcg` üzerinden gelir. Balistik fonksiyonlar rastgele sayıyı dışarıdan alır; içeride varsayılan yoktur.
5. Sonlu olmayan (NaN, ∞) girdi: kapalı (güvenli) sonuç. Sessiz varsayılan değer yazılmaz (ör. eksik BR `None` kalır, 3.7 gibi bir değer atanmaz).
6. Oyun kuralı sabitleri (Anayasa değerleri) yalnızca `ballistics::constants` ve `ballistics::rules` içinde. Yeni değer RFC ister.
7. Yorumlar ve belgeler Türkçe. Tanımlayıcılar İngilizce Rust geleneğiyle.
8. Yorum satırında `xtask-allow: <gerekçe>` işareti yalnızca doğrulanmış istisnalarda kullanılır ve gerekçe zorunludur.

## 4. Doğrulama kapısı (her değişiklikten önce ve sonra)
```
cargo run -p xtask -- verify
```
Kapı şunları denetler: kaynak kuralları (§3), belgelerin varlığı, `docs/KNOWN_GAPS.md` ↔ RFC eşleşmesi, `data/` veri sözleşmesi (bilinen açıklar hariç), `cargo test --workspace --locked`.
Kapı başarısızsa işi tamamlanmış sayma. Windows PowerShell 5.1'de komut zinciri `&&` yerine `;` ile yazılır; çıkış kodu `$LASTEXITCODE` ile okunur.

## 5. Yetki ve güvenlik kuralları (Anayasa §5.2)
- İstemci konum, isabet, zırh veya hasar iddiası gönderemez. İstemci yalnızca kontrol girdisi (`sim::Control`) gönderir; sunucu sonucu hesaplar.
- Görünüm yalnızca `sim::snapshot(Viewer)` ile üretilir. Yeni bir alan eklenirse görünürlük kuralı (kendi takım, LoS, olay filtresi) aynı değişiklikte yazılır ve sızıntı testi eklenir.
- Ağ girdisi sınırlıdır: `net::FrameDecoder` azami çerçeve ve mesaj boyutunu başlıkta reddeder. Yeni protokol katmanı aynı ilkeyi izler.
- Tekrar (replay) zinciri durumu kapsar (`state_digest`). Zincir çıpadan doğrulanır; tampon dolunca doğrulama atlanmaz.

## 6. Veri ve kural değişiklikleri
- Schema-first: yeni alan önce `crates/content/src/model.rs` içinde modellenir (`deny_unknown_fields`), sonra veri eklenir.
- Her araç, mühimmat ve harita için `schemaVersion: "2.0"` zorunludur. Kimlik biçimi: `vehicle-`, `ammo-`, `map-` önekleri.
- Doğrulayıcı (`crates/content/src/validate.rs`) kodları değiştirilirken `docs/KNOWN_GAPS.md` güncellenir. Bilinen açık giderildiğinde ilgili satır silinir; `known_gaps_still_reproduce` testi bunu zorlar.
- Denge değişikliği (BR, hasar, onarım, hız) RFC gerektirir. Ajan değer uydurmaz; taslak RFC açar ve durur.

## 7. İnsan kapıları (ajan tek başına karar vermez)
1. Yetki modeli değişikliği (sunucu/istemci sınırı, protokol uyumluluğu).
2. Anayasa, PLAYER_EXPECTATIONS veya RFC'de kabul edilmiş maddelerin değiştirilmesi.
3. Denge değerleri (BR atama, mühimmat verisi, onarım kuralları).
4. Yeni dış bağımlılık veya dil.
5. Legacy silme kararı. Kapılar `docs/MIGRATION.md` içinde tanımlıdır; geçmeden silinmez.
Anayasa §8.3 RFC + çapraz denetim iş akışı korunur; her Anayasa ve denge değişikliği §7 insan kapılı ADR/RFC onayına bağlıdır (`RFC-2026-006`, Seçenek B).

## 8. Test kuralları
- Test silinmez, `#[ignore]` ile atlanmaz, eşik gevşetilmez. Başarısız test kök nedenle düzeltilir.
- Hata düzeltmesi bir regresyon testi ile gelir. Test adı davranışı söyler.
- Kalibrasyon kapıları değişmez: KwK43 223.8 ve KwK36 154.9, M61 100.1 (±0.1 mm); DM53 652.78 (±%0.1); 10.000 atışta NaN yok; DEGRADED hız 0.70, yükleme 1.35 (Anayasa §2.1).
- Doğrulanmamış iddia yazılmaz. Çalıştırılamayan kontrol (ör. Godot binary yok) "ÇALIŞTIRILMADI" diye kaydedilir.

## 9. Commit ve devir protokolü
- Atomik commit: bir commit bir mantıksal değişiklik. Mesaj biçimi: `tür(kapsam): kısa açıklama` (ör. `fix(sim): tepe BR eşleşmesinde plan değerini yeniden hesapla`).
- Her değişiklikten sonra `HANDOFF.md` güncellenir: ne değişti, hangi kapı çalıştı, sonuç, açık riskler.
- Ajan devir kaydını ve doğrulama çıktısını yalnızca gerçekten çalıştırdığı komutlarla yazar.

## 10. Ajan iş akışı
1. `AGENTS.md`, `HANDOFF.md`, `ARCHITECTURE.md` ve ilgili crate `AGENTS.md` dosyalarını oku.
2. `cargo run -p xtask -- verify` ile temiz başlangıç durumunu doğrula.
3. Değişikliği küçük adımlara böl. Önce başarısız test (regresyon), sonra düzeltme.
4. Kapıyı tekrar çalıştır, sonra commit ve HANDOFF.
5. Bilinmeyen veya belirsiz kuralda dur, RFC taslağı aç ve bekle.

## 11. Bilinen açıklar ve yol haritası
- Açık listesi: `docs/KNOWN_GAPS.md` (her satırın bir RFC'si var).
- Geçiş durumu ve kapılar: `docs/MIGRATION.md`.
- Mimari: `ARCHITECTURE.md`. Devir: `HANDOFF.md`.
- Sonsuz geliştirme planı: `docs/PLAN_SONSUZ_GELISTIRME.md`. İş listesi: `docs/BACKLOG.md`. İnsan onayı kayıtları: `docs/ONAY_KAYITLARI.md`. Değişiklik günlüğü: `CHANGELOG.md`.

## 12. Ajan rolleri (öneri, zorunlu değil)
- Çekirdek ve sunucu (Rust): `crates/sim`, `crates/ballistics`, `crates/net`, `crates/armor-server`.
- Veri ve doğrulama: `crates/content`, `data/`, `xtask/`.
- İstemci (Faz 4 öncesi bakım): `public/`. Yeni oyun mantığı burada yazılmaz.
