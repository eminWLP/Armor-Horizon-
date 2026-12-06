/**
 * İstemci tarafı HTML/XSS koruma yardımcısı.
 * Oyuncu ve sunucu kaynaklı metinlerin DOM'a güvenli şekilde işlenmesini sağlar.
 */
export function escapeHtml(value) {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}
