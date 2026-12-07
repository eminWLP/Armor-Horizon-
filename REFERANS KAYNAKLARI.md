# REFERANS KAYNAKLARI — açık kaynak projeler: lisans sınıfı ve kullanım kuralları

Doğrulama: 2026-12-07 · Yöntem: raw.githubusercontent.com ile LICENSE dosyası, `git ls-remote` ile HEAD commit SHA. GitHub REST API bu ortamda hız sınırına takıldı; git ve raw erişimi çalıştı.

## Kullanım sınıfları

- **KULLAN:** MIT, Apache-2.0, Zlib veya MPL-2.0 (dosya bazlı). Kod veya bağımlılık olarak kullanılabilir. Atıf `THIRD_PARTY_NOTICES.md` ile zorunlu. Bağımlılık eklemek ADR gerektirir.
- **ÖĞREN:** GPL, AGPL. Kod kopyalanmaz. Clean-room: yalnızca yüksek düzey fikir ve mimari notu alınır, kod kendi yazılır.
- **BEKLE:** LICENSE dosyası yok. Kod kullanılmaz; yalnızca genel fikir. Önce yazara lisans sorulur.

## Depolar

| Ad | Depo | Commit (HEAD) | Lisans (doğrulandı) | Sınıf | Neden ilgili | Not |
|---|---|---|---|---|---|---|
| godot-3d-multiplayer-template | [devmoreir4/godot-3d-multiplayer-template](https://github.com/devmoreir4/godot-3d-multiplayer-template) | `51b2614fbd92` | MIT (LICENSE) | KULLAN | Godot 4.7 3B çok oyunculu başlangıç: hareket, oturum, netcode örnekleri | Godot istemci RPC sorunları için örnek; atıf zorunlu |
| tanks-of-freedom-ii | [P1X-in/tanks-of-freedom-ii](https://github.com/P1X-in/tanks-of-freedom-ii) | `5d3329c2faa0` | MIT (LICENSE.md) | KULLAN (kod) | Godot 4.2+ strateji oyunu, yerleşik harita editörü | Müzik CC BY / CC BY-SA: varlıklar ayrı atıf ister |
| gdext | [godot-rust/gdext](https://github.com/godot-rust/gdext) | `a800399f6ae5` | MPL-2.0 (License.txt) | KULLAN (bağımlılık) | Rust → Godot köprüsü (RFC-2026-007 için) | MPL: değiştirilen gdext dosyaları açık kalır |
| bevy | [bevyengine/bevy](https://github.com/bevyengine/bevy) | `d2a69a45b5cc` | MIT (LICENSE-MIT) | ÖĞREN | Veri odaklı ECS, sunucu-yetkili mimari referansı | Bevy'ye geçiş büyük mimari karar (ADR gerekir) |
| lightyear | [cBournhonesque/lightyear](https://github.com/cBournhonesque/lightyear) | `95ab999b288f` | MIT (LICENSE-MIT) | ÖĞREN | Sunucu-yetkili netcode: tahmin, enterpolasyon, gecikme telafisi | Bevy üzerinde; mimari referans |
| bevy_replicon | [projectharmonia/bevy_replicon](https://github.com/projectharmonia/bevy_replicon) | `a5fad57b381f` | MIT (LICENSE-MIT) | ÖĞREN | Sunucu-yetkili replikasyon ve ilgi yönetimi | Bevy üzerinde; mimari referans |
| rapier | [dimforge/rapier](https://github.com/dimforge/rapier) | `475caa3ff464` | Apache-2.0 (LICENSE) | KULLAN (ileride) | 2B/3B fizik: süspansiyon, arazi teması | Araç fiziği için büyük karar (ADR gerekir) |
| tungstenite-rs | [snapview/tungstenite-rs](https://github.com/snapview/tungstenite-rs) | `0110ba3bcd13` | MIT (LICENSE-MIT) | KULLAN (opsiyonel) | WebSocket kütüphanesi | Mevcut el sıkışma kendi kodumuz; zorunlu değil |
| tracing | [tokio-rs/tracing](https://github.com/tokio-rs/tracing) | `8d4d4d6ceaba` | MIT (LICENSE) | KULLAN (ADR ile) | Yapılandırılmış log (B-118) | Bağımlılık: ADR gerekir |
| client_rust | [prometheus/client_rust](https://github.com/prometheus/client_rust) | `25b0609ea173` | MIT (LICENSE-MIT) | KULLAN (ADR ile) | /metrics metin biçimi (B-118) | Bağımlılık: ADR gerekir |
| three.js | [mrdoob/three.js](https://github.com/mrdoob/three.js) | `cc8517e9738b` | MIT (LICENSE) | KULLAN | Tarayıcı 3B kütüphanesi | Şu an unpkg CDN'den; yerel vendor önerilir (ASSETS.md) |
| recastnavigation | [recastnavigation/recastnavigation](https://github.com/recastnavigation/recastnavigation) | `9f4ce64458df` | Zlib (License.txt) | KULLAN | Navmesh ve yol bulma (B-121) | Zlib: atıf |
| OwnWar | [demindiro/OwnWar](https://github.com/demindiro/OwnWar) | `a2a500991b78` | AGPL-3.0 (LICENSE) | ÖĞREN (yalnızca fikir) | Blok tabanlı araç yapımı, araç fiziği fikri | Kod kopyalanamaz (AGPL); clean-room |
| cargo-deny | [EmbarkStudios/cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | `ca5cb8e071ac` | MIT (LICENSE-MIT) | KULLAN (araç) | Lisans ve yama kapısı (A8) | CI'da zaten var |
| cargo-llvm-cov | [taiki-e/cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) | `72dbaf99c6db` | MIT (LICENSE-MIT) | KULLAN (araç) | Kapsam ölçümü (A14) | Nightly CI'da |
| cargo-mutants | [sourcefrog/cargo-mutants](https://github.com/sourcefrog/cargo-mutants) | `6c720ae82a17` | MIT (LICENSE) | KULLAN (araç) | Mutasyon testi (A14) | Nightly job'da || true: kapı değil |
| cargo-fuzz | [rust-fuzz/cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) | `5712ff1ddc90` | MIT (LICENSE-MIT) | KULLAN (araç) | Fuzzing (A8) | Şu an std-only fuzz döngüsü |
| jammin_lobby | [jamonholmgren/jammin_lobby](https://github.com/jamonholmgren/jammin_lobby) | `62d2c9b9c721` | LİSANS DOSYASI YOK (README: MIT) | BEKLE | Godot 4 lobi akışı fikri | Lisans netleşmeden kod kopyalanmaz; yazara sorulur |
| hovertank-22 | [EamonnMR/hovertank-22](https://github.com/EamonnMR/hovertank-22) | `0f1efc37c7c8` | LİSANS DOSYASI YOK (README: MIT) | BEKLE | Godot 3.5, GodotDetour ile yol bulma | Lisans netleşmeden kod kopyalanmaz; yazara sorulur |

## İndirme

Sabitlenmiş SHA'lar `tools/fetch_references.sh` içinde. Çalıştırma (Git Bash veya Linux/macOS): `bash tools/fetch_references.sh` (tek depo için: `bash tools/fetch_references.sh tanks-of-freedom-ii`). Hedef klasör `reference/`, `.gitignore` ile repoya girmez.

## Ajan kullanım protokolü

1. Bir fikir almadan önce ilgili depoyu `reference/` altında oku; kaynak sayfa ve SHA'yı kaydet.
2. Öğrenilen her şey `docs/ARASTIRMA_TUR.md` içine kaynak URL + SHA ile yazılır.
3. KULLAN sınıfı kod alınırsa: dosyaya kaynak ve lisans notu eklenir, `THIRD_PARTY_NOTICES.md` güncellenir.
4. ÖĞREN sınıfı kodda hiçbir satır kopyalanmaz; kendi implementasyonu yazılır ve bağımsızlığı testle gösterilir.
5. BEKLE sınıfı depoya dokunulmaz; yazara lisans sorusu `docs/BACKLOG_V2.md`'ye eklenir.
6. Yeni bağımlılık için ADR yazılır (AGENTS.md §7, OPERASYON_MODELI §5).

## Düzeltme notu

Önceki araştırmada JamminLobby ve Hovertank '22 için 'MIT' yazılmıştı. Bu, LICENSE dosyası doğrulanmadan yazılmış bir iddiaydı; yukarıdaki tabloda düzeltildi. Tanks of Freedom II ve Godot 3D Multiplayer Template için lisanslar artık doğrulanmış durumda (MIT).
