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

	print("Godot headless security tests PASSED (5/5)")
	server.free()
	quit(0)
