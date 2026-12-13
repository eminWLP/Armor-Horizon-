# ANAYASA KAPSAMI — Madde ↔ Test Eşleme Tablosu (`B-011`)

Her Anayasa maddesi gerçek bir test veya kapı komutuna bağlıdır (`cargo test --workspace --locked` ve `cargo run -p xtask -- verify`).

| Anayasa Maddesi | Kural Özeti | Durum | Kanıt (Test / Kapı) |
|---|---|---|---|
| §2.1 Kurtarma (Recovery FSM) | Çarpanlar `0.70` hız, `1.35` yükleme; dost yardımı süresi kısaltır; kritik hasar süre bitince imhaya gider | Test var | `degraded_recovery_uses_constitution_values` (`crates/ballistics/tests/physics.rs`), `ally_assist_shortens_recovery_and_caps_speed`, `critical_failure_expires_into_destruction` (`crates/sim/src/world.rs`) |
| §3.1 Zırh & Balistik | De Marre, Lanz-Odermatt DM53, aşırı kalibre, sekme, şarapnel, HESH, rüzgar/uçuş | Test var | `de_marre_matches_constitution_targets_within_0_1_mm`, `lanz_odermatt_dm53_within_0_1_percent`, `overmatch_neutralizes_armor_and_ricochet_needs_steep_angle`, `spall_fraction_is_clamped_and_zero_without_penetration`, `a2_hesh_spall_scales_with_explosive_mass_and_ignores_slope` (`crates/ballistics/tests/physics.rs`) |
| §5.1 Topluluk & Eşleştirme | BR sınırları, 0.7/1.0 pencere, squad paritesi, 2 SPG sınırı, 10k kuyruk | Test var | `crates/sim/tests/matchmaker.rs` (`era_boundaries_follow_constitution`, `b111_matchmaker_caps_spg_at_two_per_team`, `a4_10k_queue_simulation_reports_zero_stale_failures`) |
| §5.2 Görünürlük & Güvenlik | Takım bazlı PVS, seyirci izolasyonu, aim-snap denetimi, Origin/CSRF/hız sınırı | Test var | `hidden_enemy_fire_is_not_leaked_to_allies`, `spectator_snapshot_contains_no_vehicles`, `aim_snap_over_90_deg_five_times_flags_vehicle_for_audit` (`crates/sim`), `crates/server/tests/server_e2e.rs` (`s1`, `s2`, `s3`, `a8`) |
| §5.3 Tekrar (Replay) Zinciri | SHA-256 hash zinciri, tampon sarması doğrulaması, v1/v2 arşiv ve yeniden simülasyon | Test var | `crates/sim/src/replay.rs`, `crates/sim/tests/determinism.rs`, `b116_replay_v1_v2_roundtrip_and_resim_state_digest_matches` (`crates/sim/src/world.rs`), `b116_replay_export_endpoint_returns_valid_v2_archive` (`crates/server/tests/server_e2e.rs`) |
| §6.1 / A9–A13 Bütçe | LOD0 ≤ 12.000 üçgen, ≤ 2 çizim çağrısı, WASM ≤ 2 MB | Kapı var | `check_wasm_and_lod_budget` (`xtask/src/main.rs`) |
| §7 Erişilebilirlik | Renk körü paleti, Okabe-Ito modül şeması, ARIA/focus/reduced-motion, TR/EN i18n | Test var | `b114_tr_and_en_i18n_have_100_percent_key_coverage` (`crates/content/src/i18n.rs`), `public/index.html`, `public/styles.css` |
| §8.2 Sunucu Tick Bütçesi | 16v16 botlu maçta ortalama tick ≤ 3.0 ms | Ölçüm var | `cargo run --release -p xtask -- bench` (`avgTickMs: 0.975 ms`) |
| §8.3 Yönetişim & Açıklar | Bilinen açıklar RFC/onay kaydına bağlı, 0 gizli varsayılan | Test var | `known_gaps_still_reproduce_so_the_list_stays_honest` (`crates/content/tests/repo_data.rs`), `docs/ONAY_KAYITLARI.md`, `docs/KNOWN_GAPS.md` |
