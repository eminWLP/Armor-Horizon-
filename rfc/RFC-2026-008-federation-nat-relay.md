# RFC-2026-008: Topluluk Sunucusu Federasyonu, NAT Geçişi ve Relay Politikası (`B-017`)

- **Durum:** TASLAK — İNSAN KARARI BEKLİYOR (Anayasa §5.1, Epik E9)
- **Tarih:** 2026-12-13
- **Bağlam:** Yetkili oyun sunucusu (`crates/server`) varsayılan olarak `127.0.0.1` üzerinde çalışır ve `/api/federation` tek shard bilgisini döner. Çoklu topluluk sunucusu federasyonu, NAT arkasındaki barındırıcılar ve relay trafiği ağ bağlama / gizlilik / güvenlik politikası içerir.

## 1. Önerilen Seçenekler
1. **Seçenek A — Doğrudan Topluluk Kayıt Defteri (Opt-in):**
   - Sunucular yalnızca açıkça yapılandırıldığında (`FEDERATION_DIRECTORY_URL` set edildiğinde) imzalı shard özetini bildirir.
   - NAT arkasındaki sunucular için açık kaynak STUN/TURN veya WireGuard tüneli belgelenir; varsayılan olarak kapalıdır.
2. **Seçenek B — Yetkili Relay Ağı:**
   - Gönüllü topluluk relay düğümleri üzerinden şifreli WebSocket/UDP aktarımı; istemci IP'si gizli kalır ancak relay bant genişliği maliyeti ve güven sınırı doğar.

## 2. Güvenlik ve Gizlilik Sınırları
- Varsayılan bağlama adresi `127.0.0.1` kalır (`docs/SECURITY.md`).
- Relay veya federasyon dizinine IP/telemetri gönderimi varsayılan olarak kapalıdır (`telemetryOptIn: false`).
- Ücretli SaaS relay servisi eklenmez.

## 3. İnsan Kararı Gereken Sorular
- Federasyon dizini için Seçenek A mı, Seçenek B mi tercih edilir?
- Shard kimlik doğrulaması için Ed25519 anahtar çifti eklenmesine onay veriliyor mu (ADR gerektirir)?
