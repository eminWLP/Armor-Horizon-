//! Türkçe ve İngilizce arayüz çeviri sözlüğü (B-114).
//! Her anahtar hem `tr` hem `en` dilinde birebir tanımlıdır.

/// Desteklenen arayüz dilleri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    Tr,
    En,
}

impl Locale {
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "tr" | "tr-tr" => Locale::Tr,
            _ => Locale::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Locale::Tr => "tr",
            Locale::En => "en",
        }
    }
}

/// Çeviri çifti: `(anahtar, Türkçe, İngilizce)`.
pub const I18N_ENTRIES: &[(&str, &str, &str)] = &[
    ("hud.team.allies", "MÜTTEFİKLER", "ALLIES"),
    ("hud.team.axis", "MİHVER", "AXIS"),
    ("hud.reticle.ready", "HAZIR", "READY"),
    ("hud.reticle.reloading", "YÜKLENİYOR", "RELOADING"),
    ("hud.net.auth", "30Hz YETKİLİ", "30Hz AUTH"),
    ("hud.optic.zoom", "NİŞANGAH", "OPTIC"),
    ("menu.deploy", "SAVAŞA KATIL", "DEPLOY"),
    ("menu.spectate", "İZLE", "SPECTATE"),
    ("menu.reset", "MAÇI SIFIRLA", "RESET MATCH"),
    ("menu.language", "DİL: TR", "LANG: EN"),
    ("mod.mute", "SUSTUR", "MUTE"),
    ("mod.report", "BİLDİR", "REPORT"),
    ("status.disconnected", "BAĞLANTI KESİLDİ", "DISCONNECTED"),
    ("status.connected", "BAĞLI", "CONNECTED"),
];

/// Verilen anahtarın seçilen dildeki karşılığını döner.
pub fn translate(locale: Locale, key: &str) -> Option<&'static str> {
    I18N_ENTRIES.iter().find_map(|(k, tr, en)| {
        if *k == key {
            Some(match locale {
                Locale::Tr => *tr,
                Locale::En => *en,
            })
        } else {
            None
        }
    })
}

/// Her iki dilde tüm anahtarların boş olmayan karşılığa sahip olduğunu doğrular.
pub fn verify_full_coverage() -> Result<usize, &'static str> {
    for (k, tr, en) in I18N_ENTRIES {
        if k.trim().is_empty() || tr.trim().is_empty() || en.trim().is_empty() {
            return Err("bos i18n anahtari veya cevirisi");
        }
    }
    Ok(I18N_ENTRIES.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b114_tr_and_en_i18n_have_100_percent_key_coverage() {
        let count = verify_full_coverage().expect("tum anahtarlar dolu olmali");
        assert!(count >= 14);
        for (k, _, _) in I18N_ENTRIES {
            assert!(translate(Locale::Tr, k).is_some());
            assert!(translate(Locale::En, k).is_some());
        }
        assert_eq!(Locale::from_code("tr").code(), "tr");
        assert_eq!(Locale::from_code("en").code(), "en");
    }
}
