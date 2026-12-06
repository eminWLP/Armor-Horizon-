# SECURITY.md — Armor Horizon Güvenlik Modeli ve Yüzeyler

## 1. Saldırı Yüzeyleri ve Kontroller

| Yüzey | Protokol / Uç | Uygulanan Koruma |
|---|---|---|
| WebSocket Oyun Akışı | `GET /` (`Upgrade: websocket`) | `Origin` doğrulaması (`ALLOWED_ORIGINS` veya `127.0.0.1`/`localhost` + aktif `PORT`), izinsiz Origin → `403 Forbidden`; `net::FrameDecoder` başlıkta boyut sınırı |
| Durum Değiştiren HTTP API | `POST /api/reset`, `POST /api/matchmaker/*` | CSRF koruması: zorunlu `X-Armor-Client` özel başlığı + `Origin` doğrulaması; eksik/yabancı istek → `403 Forbidden` |
| İstemci Hata Günlüğü | `POST /api/client-error` | Azami gövde boyutu `1024` bayt (`400`), IP başına dakikalık `10` istek hız sınırı (`429`), `\r`/`\n`/kontrol karakteri temizliği |
| Statik Dosya Sunumu | `GET /*` (`public/`) | `..` yol geçişi (path traversal) reddi (`403`) |
| Bağlantı Sınırı | TCP dinleyici | IP başına azami `8` eşzamanlı bağlantı (`MAX_CONNECTIONS_PER_IP`) |
| Simülasyon Otoritesi | `crates/sim` | İstemci yalnızca `sim::Control` gönderir; sonlu olmayan girdiler sıfırlanır; görünüm `Viewer::Team` PVS ile filtrelenir |

## 2. Ağ Bağlama Politikası ve `PORT`
- Varsayılan dinleme adresi yalnızca yerel geri döngüdür: `127.0.0.1` (varsayılan `PORT=8080`, `PORT` ortam değişkeniyle değiştirilebilir).
- `ALLOWED_ORIGINS` ortam değişkeni virgülle ayrılmış izinli origin listesi alır; tanımlı değilse `http://127.0.0.1:<PORT>` ve `http://localhost:<PORT>` kullanılır.
- **İnsan Kapısı (`0.0.0.0` ve TLS):** Dinleme adresini `0.0.0.0` yapmak, dış ağa açmak veya TLS/kimlik doğrulama modeli eklemek **kabul edilmiş ADR ve insan onayı** gerektirir (`AGENTS.md` §7). Ajanlar bu adresi tek başına değiştiremez.
