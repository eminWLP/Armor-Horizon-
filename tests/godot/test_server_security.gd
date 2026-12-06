extends SceneTree

func _init() -> void:
	var server_script := load("res://server.gd")
	var server: Node = server_script.new()
	server._ready()

	assert(server.register_peer(101, "127.0.0.1"), "İlk eş kaydı başarılı olmalı")

	# 1. Geçerli girdi kabul edilmeli
	var ok_input := {
		"sequence": 1,
		"position": Vector3(0.5, 0.0, 0.0),
		"forward": Vector3(1.0, 0.0, 0.0)
	}
	assert(server.validate_and_apply_input(101, ok_input, 1000), "Geçerli hareket kabul edilmeli")

	# 2. NaN konumu reddedilmeli (AUDIT K8)
	var nan_input := {
		"sequence": 2,
		"position": Vector3(NAN, 0.0, 0.0),
		"forward": Vector3(1.0, 0.0, 0.0)
	}
	assert(not server.validate_and_apply_input(101, nan_input, 1033), "NaN konumu kesinlikle reddedilmeli")

	# 3. 5000 m ışınlanma sıçraması reddedilmeli (AUDIT K8)
	var jump_input := {
		"sequence": 3,
		"position": Vector3(5000.0, 0.0, 0.0),
		"forward": Vector3(1.0, 0.0, 0.0)
	}
	assert(not server.validate_and_apply_input(101, jump_input, 1066), "5000m ışınlanma reddedilmeli")

	# 4. Sıfır ileri vektörü reddedilmeli (AUDIT §3.10)
	var zero_fwd := {
		"sequence": 4,
		"position": Vector3(0.6, 0.0, 0.0),
		"forward": Vector3.ZERO
	}
	assert(not server.validate_and_apply_input(101, zero_fwd, 1100), "Sıfır ileri vektörü reddedilmeli")

	# 5. Tüm harita ve varlık doğrulaması sunucu başlangıcında geçmiş olmalı
	assert(server.loaded_assets >= 13, "Tüm harici veri dosyaları yüklenmiş olmalı")

	# 6. Godot De Marre kalibrasyon doğrulaması (ADR-001 float32 toleransı <= 0.2 mm)
	var kwk43: float = server.compute_de_marre_penetration(88.0, 10.2, 1000.0)
	var kwk36: float = server.compute_de_marre_penetration(88.0, 10.2, 773.0)
	var m61: float = server.compute_de_marre_penetration(75.0, 6.79, 619.0)
	assert(absf(kwk43 - 223.8) <= 0.2, "Godot KwK43 De Marre sapması")
	assert(absf(kwk36 - 154.9) <= 0.2, "Godot KwK36 De Marre sapması")
	assert(absf(m61 - 100.1) <= 0.2, "Godot M61 De Marre sapması")

	# 7. Godot Lanz-Odermatt DM53 kalibrasyon doğrulaması (ADR-001 <= %0.5)
	var dm53: float = server.compute_lanz_odermatt_penetration(685.0, 23.0, 17500.0, 1750.0, 0.0)
	assert(absf(dm53 - 652.78) / 652.78 <= 0.005, "Godot DM53 Lanz-Odermatt sapması")

	# 8. Godot sunucu atış hızı sınırı (5.0s) ve NaN yön reddi doğrulaması
	assert(server.validate_and_apply_fire(101, Vector3(0.0, 0.0, 1.0), 2000), "Geçerli ilk atış kabul edilmeli")
	assert(not server.validate_and_apply_fire(101, Vector3(0.0, 0.0, 1.0), 2500), "5 saniye içindeki hızlı ikinci atış reddedilmeli")
	assert(not server.validate_and_apply_fire(101, Vector3(NAN, 0.0, 0.0), 8000), "NaN atış yönü reddedilmeli")
	assert(server.validate_and_apply_fire(101, Vector3(1.0, 0.0, 0.0), 7500), "5 saniye dolduktan sonra atış kabul edilmeli")

	# 9. Harita sınırı dışı konum reddi doğrulaması
	var oob_input := {
		"sequence": 10,
		"position": Vector3(9999.0, 0.0, 0.0),
		"forward": Vector3(1.0, 0.0, 0.0)
	}
	assert(not server.validate_and_apply_input(101, oob_input, 8000), "Harita sınırı dışı konum reddedilmeli")

	# 10. Yangın söndürme (FPE) hak ve durum doğrulaması
	# UYARI: Üretimde ulaşılamaz durum enjekte ediliyor (ölü RPC yolu: submit_fire, submit_extinguish ve sync_impact_event istemci tarafından çağrılmıyor).
	assert(not server.validate_and_apply_extinguish(101), "Yangın yokken söndürme reddedilmeli")
	server.peers[101]["fire_ticks"] = 90
	assert(server.validate_and_apply_extinguish(101), "Yangın varken ilk FPE hakkı kabul edilmeli")
	assert(int(server.peers[101]["extinguisher_charges"]) == 1, "FPE hakkı 1 azalmalı")
	server.peers[101]["fire_ticks"] = 60
	server.peers[101]["extinguisher_charges"] = 0
	assert(not server.validate_and_apply_extinguish(101), "FPE hakkı 0 iken söndürme reddedilmeli")

	# 11. Godot sekme olasılığı ve aşırı kalibre (overmatch) parite doğrulaması
	assert(server.compute_ricochet_probability(76.0, 88.0, 100.0) > 0.25, "76 derecede sekme olasılığı > 0.25 olmalı")
	assert(server.compute_ricochet_probability(76.0, 150.0, 10.0) == 0.0, "Aşırı kalibrede (7x) sekme 0 olmalı")

	# 12. 60 Hz hız kapısı (move_budget_m) testi: 2 saniyede toplam kabul edilen mesafe <= 50.0 m
	assert(server.register_peer(102, "127.0.0.2"), "İkinci eş kaydı başarılı olmalı")
	server.peers[102]["last_time_ms"] = 1000
	server.peers[102]["move_budget_m"] = 5.5
	var sim_ms: int = 1000
	var accepted_dist: float = 0.0
	for i in range(120):
		var dt_ms: int = 17 if (i % 3) != 0 else 16
		sim_ms += dt_ms
		var cur_pos: Vector3 = server.peers[102]["position"]
		# Her mesajda 60 Hz hız sınırının hemen altında (veya sabit 0.45 m) adım dene
		var try_pos: Vector3 = cur_pos + Vector3(0.45, 0.0, 0.0)
		var inp := {
			"sequence": i + 1,
			"position": try_pos,
			"forward": Vector3(1.0, 0.0, 0.0)
		}
		if server.validate_and_apply_input(102, inp, sim_ms):
			accepted_dist = (server.peers[102]["position"] as Vector3).x
	assert(accepted_dist <= 50.0, "60 Hz 2s toplam mesafe <= 50.0m olmalı, ölçülen=%.2f" % accepted_dist)

	print("Godot headless security & ballistics tests PASSED (12/12)")
	server.free()
	quit(0)
