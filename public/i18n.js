/* B-114: İstemci arayüzü TR/EN çeviri sözlüğü */
(function initArmorI18n(global) {
  const DICTS = {
    tr: {
      "hud.team.allies": "MÜTTEFİKLER",
      "hud.team.axis": "MİHVER",
      "hud.reticle.ready": "HAZIR",
      "hud.reticle.reloading": "YÜKLENİYOR",
      "hud.net.auth": "30Hz YETKİLİ",
      "hud.optic.zoom": "NİŞANGAH",
      "menu.deploy": "SAVAŞA KATIL",
      "menu.spectate": "İZLE",
      "menu.reset": "MAÇI SIFIRLA",
      "menu.language": "DİL: TR",
      "mod.mute": "SUSTUR",
      "mod.report": "BİLDİR",
      "status.disconnected": "BAĞLANTI KESİLDİ",
      "status.connected": "BAĞLI"
    },
    en: {
      "hud.team.allies": "ALLIES",
      "hud.team.axis": "AXIS",
      "hud.reticle.ready": "READY",
      "hud.reticle.reloading": "RELOADING",
      "hud.net.auth": "30Hz AUTH",
      "hud.optic.zoom": "OPTIC",
      "menu.deploy": "DEPLOY",
      "menu.spectate": "SPECTATE",
      "menu.reset": "RESET MATCH",
      "menu.language": "LANG: EN",
      "mod.mute": "MUTE",
      "mod.report": "REPORT",
      "status.disconnected": "DISCONNECTED",
      "status.connected": "CONNECTED"
    }
  };

  let currentLocale = "en";
  try {
    const saved = global.localStorage && global.localStorage.getItem("ah_locale");
    if (saved === "tr" || saved === "en") currentLocale = saved;
  } catch (_) {}

  function t(key) {
    const d = DICTS[currentLocale] || DICTS.en;
    return d[key] || DICTS.en[key] || key;
  }

  function applyI18n(root) {
    const scope = root || global.document;
    if (!scope || !scope.querySelectorAll) return;
    scope.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = t(key);
    });
    if (global.document && global.document.documentElement) {
      global.document.documentElement.lang = currentLocale;
    }
  }

  function setLocale(next) {
    currentLocale = next === "tr" ? "tr" : "en";
    try {
      if (global.localStorage) global.localStorage.setItem("ah_locale", currentLocale);
    } catch (_) {}
    applyI18n();
    return currentLocale;
  }

  function toggleLocale() {
    return setLocale(currentLocale === "en" ? "tr" : "en");
  }

  global.ArmorI18n = { t, setLocale, toggleLocale, applyI18n, getLocale: () => currentLocale, dicts: DICTS };
  if (global.document) {
    global.document.addEventListener("DOMContentLoaded", () => applyI18n());
  }
})(typeof window !== "undefined" ? window : globalThis);
