# AGENTS.md — `crates/content`

Amaç: `data/` veri sözleşmesi (schemaVersion 2.0), yükleyici ve doğrulayıcı.

## Kurallar
- Yeni alan önce `model.rs` içinde modellenir; `deny_unknown_fields` korunur.
- Doğrulayıcı kodu eklenir veya değişirse `docs/KNOWN_GAPS.md` ve `tests/repo_data.rs` aynı değişiklikte güncellenir.
- Bilinen açık kapandığında listeden silinir; test bunu zorlar.
- Sayısal alanlar için değer uydurulmaz. Eksik değer verinin eksikliği olarak raporlanır.
