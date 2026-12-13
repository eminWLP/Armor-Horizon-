# RFC-2026-009: İkili (Binary) Snapshot Protokolü v3 (`B-010`)

- **Durum:** TASLAK — İNSAN KARARI BEKLİYOR (Epik E5, Protokol Kırıcı Değişiklik Kapısı)
- **Tarih:** 2026-12-13
- **Bağlam:** `SnapshotDelta` JSON v2 (`B-104`) 32 araçlı `xtask bench` ölçümünde tam snapshot (`48.469` bayt) ile fark (`47.883` bayt) üretir; tam ikili kuantalama (`i16` konum/açı + bitmask) olmadan bant genişliği düşüşü sınırlı kalır.

## 1. Önerilen İkili Çerçeve (`protocolVersion: 3`)
- **Başlık:** `[u8 version=3][u64 tick][u16 flags][u16 vehicle_count]`
- **Araç kaydı:** `[u16 id_idx][i32 x_cm][i32 y_cm][i32 z_cm][i16 yaw_mrad][i16 turret_mrad][u8 flags]` (~19 bayt/araç → 32 araç ~620 bayt/tik).
- **Geri dönüş:** `protocolVersion: 1` (tam JSON) ve `protocolVersion: 2` (`SnapshotDelta` JSON) korunur.

## 2. İnsan Kararı Gereken Sorular
- WebSocket ikili çerçeve (`opcode 0x2`) etkinleştirme ve kuantalama hassasiyetine (`cm` / `mrad`) onay veriliyor mu?
