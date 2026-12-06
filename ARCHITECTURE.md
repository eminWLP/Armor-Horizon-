# ARCHITECTURE.md — Armor Horizon Sistem Mimarisi

`Armor Horizon`, çok dilli (Polyglot) ve sunucu otoriteli bir birleşik silahlı muharebe simülasyonudur.

```mermaid
flowchart LR
  subgraph RustCore["Rust Çekirdeği (rust/)"]
    BC["ballistics_core (lib.rs)"] -->|wasm32-unknown-unknown| WASM["src/core/ballistics.wasm"]
    BC -->|rlib| AS["armor_server (main.rs :8081)"]
  end

  subgraph NodeAuth["Node.js Otoriter Sunucu (src/)"]
    WASM --> BW["ballistics_wasm.js"]
    BW --> BAL["ballistics.js / los.js / damage.js / matchmaker.js"]
    BAL --> SIM["simulation.js (30 Hz + PVS + Replay)"]
    AI["ai.js (Taktik Bot)"] --> SIM
    ERR["error_handler.js (GlobalErrorHandler)"] --> SRV["server.js (:8080) & ws.js"]
    SIM --> SRV
  end

  subgraph Clients["İstemciler"]
    SRV <-->|WebSocket + HTTP| WEB["public/game.js (Three.js + Wasm)"]
    GD["main.gd / server.gd (Godot 4.7 :27015)"]
  end
```

## Alt Sistem Sorumlulukları
1. **Rust/Wasm Çekirdeği (`rust/ballistics_core`):** Tüm kritik matematik/geometri (De Marre, Lanz-Odermatt, overmatch, sekme, şarapnel, rüzgârlı uçuş sürüklemesi, 3B AABB/duman LoS, PVS görüş konisi, Akustik TDOA, BR/Çağ kuralları, hasar çarpanları) deterministik `f64` olarak Rust'ta koşar ve hem Node sunucusu hem tarayıcı Hangar/Nişangâh analizörü tarafından paylaşılır.
2. **Yerel Rust Sunucusu (`rust/armor_server`):** Harici bağımlılık olmadan `/health`, `/api/armor-analyze`, `/api/tdoa-demo` ve statik dosyaları doğrudan Rust üzerinden sunar.
3. **Otoriter 30 Hz Simülasyon (`src/core/simulation.js`):** İstemci güvenilmezdir; tüm mermi, zırh, Gövde Siperi (Hull-Down), KMT Sis Topçusu, İHA/ECM/LWR, APS/ERA ve PVS Fog-of-War kararları sunucuda verilir ve SHA-256 tekrar zinciri ile mühürlenir.
4. **Godot 4.7 (`server.gd`, `main.gd`):** ENet UDP çok oyunculu paritesi (`submit_input`, `submit_fire`, `submit_extinguish`, `sync_impact_event`) ve 11 maddelik başsız güvenlik test paketi.
