extends Node3D

const GRAVITY := 9.80665
const SHELL_SPEED := 619.0

var player_tank: Node3D
var player_turret: Node3D
var player_barrel: Node3D
var enemy_tank: Node3D
var camera: Camera3D
var hud_label: Label

var hull_yaw := 0.0
var turret_yaw := 0.0
var gun_pitch := 0.02
var speed := 0.0
var reload_timer := 0.0
var optic_zoom := false
var input_seq := 0
var projectiles: Array[Dictionary] = []
var client_peer: ENetMultiplayerPeer

var shared_allies_mat: StandardMaterial3D
var shared_axis_mat: StandardMaterial3D
var shared_ground_mat: StandardMaterial3D
var shared_shell_mat: StandardMaterial3D
var shared_bunker_mat: StandardMaterial3D
var enemy_hp := 100.0
var enemy_dir := 1.0
var enemy_reload := 3.5
var enemy_respawn := 0.0
var capture_progress := 0.0
var capture_ring: MeshInstance3D
var hit_msg := ""
var hit_msg_timer := 0.0
var remote_tanks := {}

func _ready() -> void:
	Engine.physics_ticks_per_second = 30
	_init_materials()
	_build_world()
	_connect_if_requested()

func _init_materials() -> void:
	shared_allies_mat = StandardMaterial3D.new()
	shared_allies_mat.albedo_color = Color(0.24, 0.34, 0.22)
	shared_allies_mat.roughness = 0.78

	shared_axis_mat = StandardMaterial3D.new()
	shared_axis_mat.albedo_color = Color(0.36, 0.32, 0.27)
	shared_axis_mat.roughness = 0.78

	shared_ground_mat = StandardMaterial3D.new()
	shared_ground_mat.albedo_color = Color(0.25, 0.30, 0.22)
	shared_ground_mat.roughness = 0.94

	shared_shell_mat = StandardMaterial3D.new()
	shared_shell_mat.albedo_color = Color(1.0, 0.75, 0.2)
	shared_shell_mat.emission_enabled = true
	shared_shell_mat.emission = Color(1.0, 0.65, 0.15)

	shared_bunker_mat = StandardMaterial3D.new()
	shared_bunker_mat.albedo_color = Color(0.36, 0.38, 0.40)
	shared_bunker_mat.roughness = 0.88

func _build_world() -> void:
	var ground := MeshInstance3D.new()
	var ground_mesh := BoxMesh.new()
	ground_mesh.size = Vector3(600.0, 2.0, 600.0)
	ground.mesh = ground_mesh
	ground.material_override = shared_ground_mat
	ground.position = Vector3(0.0, -1.0, 0.0)
	add_child(ground)

	var sun := DirectionalLight3D.new()
	sun.position = Vector3(0.0, 80.0, 0.0)
	sun.rotation_degrees = Vector3(-55.0, -35.0, 0.0)
	sun.shadow_enabled = true
	add_child(sun)

	var environment := WorldEnvironment.new()
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.42, 0.58, 0.72)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.55, 0.62, 0.68)
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	environment.environment = env
	add_child(environment)

	# Prosedürel birleştirilmiş ArrayMesh tanklar (<=2 çizim çağrısı/araç - Anayasa §6.1)
	var player_parts := _make_tank_merged(shared_allies_mat)
	player_tank = player_parts.root
	player_turret = player_parts.turret
	player_barrel = player_parts.barrel
	player_tank.position = Vector3(-80.0, 0.0, 0.0)
	add_child(player_tank)

	var enemy_parts := _make_tank_merged(shared_axis_mat)
	enemy_tank = enemy_parts.root
	enemy_tank.position = Vector3(80.0, 0.0, 0.0)
	enemy_tank.rotation.y = PI
	add_child(enemy_tank)

	# Taktik siperler (Bunker)
	# Harita engelleri JSON veri sözleşmesinden yüklenir (CONTRIBUTING.md)
	var map_loaded := false
	if FileAccess.file_exists("res://data/maps/wwii-test-range.json"):
		var f := FileAccess.open("res://data/maps/wwii-test-range.json", FileAccess.READ)
		if f != null:
			var parsed: Variant = JSON.parse_string(f.get_as_text())
			if typeof(parsed) == TYPE_DICTIONARY and parsed.has("obstacles"):
				for obs in parsed.obstacles:
					var pos: Dictionary = obs.position
					var sz: Dictionary = obs.size
					var obs_inst := MeshInstance3D.new()
					var obs_mesh := BoxMesh.new()
					obs_mesh.size = Vector3(float(sz.x), float(sz.y), float(sz.z))
					obs_inst.mesh = obs_mesh
					obs_inst.material_override = shared_bunker_mat
					obs_inst.position = Vector3(float(pos.x), float(pos.y) + float(sz.y) * 0.5, float(pos.z))
					add_child(obs_inst)
				map_loaded = true
	if not map_loaded:
		for pos in [Vector3(-28.0, 2.0, -18.0), Vector3(28.0, 2.0, 18.0), Vector3(0.0, 2.0, -52.0)]:
			var bunker := MeshInstance3D.new()
			var b_mesh := BoxMesh.new()
			b_mesh.size = Vector3(12.0, 4.0, 10.0)
			bunker.mesh = b_mesh
			bunker.material_override = shared_bunker_mat
			bunker.position = pos
			add_child(bunker)

	# Merkez Ele Geçirme Bölgesi (B)
	capture_ring = MeshInstance3D.new()
	var torus := TorusMesh.new()
	torus.inner_radius = 23.5
	torus.outer_radius = 25.0
	capture_ring.mesh = torus
	var cap_mat := StandardMaterial3D.new()
	cap_mat.albedo_color = Color(0.96, 0.70, 0.25)
	cap_mat.emission_enabled = true
	cap_mat.emission = Color(0.96, 0.70, 0.25)
	capture_ring.material_override = cap_mat
	capture_ring.position = Vector3(0.0, 0.12, 0.0)
	add_child(capture_ring)

	camera = Camera3D.new()
	camera.current = true
	add_child(camera)

	hud_label = Label.new()
	hud_label.position = Vector2(20.0, 20.0)
	add_child(hud_label)

	# Merkez Nişangâh Artısı (2D CanvasLayer)
	var ui_layer := CanvasLayer.new()
	var h_bar := ColorRect.new()
	h_bar.color = Color(1.0, 0.78, 0.25, 0.85)
	h_bar.size = Vector2(24.0, 2.0)
	h_bar.set_anchors_preset(Control.PRESET_CENTER)
	h_bar.offset_left = -12.0
	h_bar.offset_right = 12.0
	h_bar.offset_top = -1.0
	h_bar.offset_bottom = 1.0
	ui_layer.add_child(h_bar)

	var v_bar := ColorRect.new()
	v_bar.color = Color(1.0, 0.78, 0.25, 0.85)
	v_bar.size = Vector2(2.0, 24.0)
	v_bar.set_anchors_preset(Control.PRESET_CENTER)
	v_bar.offset_left = -1.0
	v_bar.offset_right = 1.0
	v_bar.offset_top = -12.0
	v_bar.offset_bottom = 12.0
	ui_layer.add_child(v_bar)
	add_child(ui_layer)

func _make_tank_merged(mat: StandardMaterial3D) -> Dictionary:
	var root := Node3D.new()

	# 1. Çizim çağrısı: Gövde ArrayMesh
	var st_hull := SurfaceTool.new()
	st_hull.begin(Mesh.PRIMITIVE_TRIANGLES)
	var hull_box := BoxMesh.new()
	hull_box.size = Vector3(5.8, 1.4, 2.8)
	st_hull.append_from(hull_box, 0, Transform3D(Basis.IDENTITY, Vector3(0.0, 0.7, 0.0)))
	var hull_inst := MeshInstance3D.new()
	hull_inst.mesh = st_hull.commit()
	hull_inst.material_override = mat
	root.add_child(hull_inst)

	# 2. Çizim çağrısı: Taret + Namlu ArrayMesh
	var turret_pivot := Node3D.new()
	turret_pivot.position = Vector3(0.0, 1.5, 0.0)

	var st_turret := SurfaceTool.new()
	st_turret.begin(Mesh.PRIMITIVE_TRIANGLES)
	var turret_cyl := CylinderMesh.new()
	turret_cyl.top_radius = 1.0
	turret_cyl.bottom_radius = 1.2
	turret_cyl.height = 0.9
	st_turret.append_from(turret_cyl, 0, Transform3D(Basis.IDENTITY, Vector3(0.0, 0.45, 0.0)))

	var barrel_cyl := CylinderMesh.new()
	barrel_cyl.top_radius = 0.11
	barrel_cyl.bottom_radius = 0.14
	barrel_cyl.height = 3.4
	var barrel_xform := Transform3D(Basis(Vector3.FORWARD, -PI * 0.5), Vector3(2.4, 0.45, 0.0))
	st_turret.append_from(barrel_cyl, 0, barrel_xform)

	var turret_inst := MeshInstance3D.new()
	turret_inst.mesh = st_turret.commit()
	turret_inst.material_override = mat
	turret_pivot.add_child(turret_inst)
	root.add_child(turret_pivot)

	return {"root": root, "turret": turret_pivot, "barrel": turret_inst}

func _connect_if_requested() -> void:
	for arg in OS.get_cmdline_args():
		if arg.begins_with("--connect="):
			var host := arg.substr(10)
			client_peer = ENetMultiplayerPeer.new()
			if client_peer.create_client(host, 27015) == OK:
				multiplayer.multiplayer_peer = client_peer
				print("Connected to Armor Horizon server at %s:27015" % host)

@rpc("any_peer", "call_remote", "unreliable_ordered")
func submit_input(_input: Dictionary) -> void:
	return

@rpc("authority", "call_remote", "unreliable_ordered")
func sync_world_state(snapshot: Dictionary) -> void:
	var peers_dict: Dictionary = snapshot.get("peers", {})
	var my_id := multiplayer.get_unique_id()
	for pid in peers_dict.keys():
		if int(pid) == my_id:
			continue
		var pdata: Dictionary = peers_dict[pid]
		if not remote_tanks.has(pid):
			var parts := _make_tank_merged(shared_axis_mat)
			add_child(parts.root)
			remote_tanks[pid] = parts.root
		var node: Node3D = remote_tanks[pid]
		node.position = pdata.get("position", Vector3.ZERO)
		var fwd: Vector3 = pdata.get("forward", Vector3.FORWARD)
		if fwd.length_squared() > 0.001:
			node.rotation.y = atan2(-fwd.z, fwd.x)

func _input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		var sens := 0.0012 if optic_zoom else 0.0025
		turret_yaw -= event.relative.x * sens
		gun_pitch = clampf(gun_pitch - event.relative.y * sens, -0.15, 0.38)
	elif event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT and event.pressed:
			if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
				Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
			else:
				_try_fire()
		elif event.button_index == MOUSE_BUTTON_RIGHT and event.pressed:
			optic_zoom = not optic_zoom

func _try_fire() -> void:
	if reload_timer > 0.0:
		return
	reload_timer = 5.2
	var dir := Vector3(cos(turret_yaw) * cos(gun_pitch), sin(gun_pitch), -sin(turret_yaw) * cos(gun_pitch)).normalized()
	var mesh := MeshInstance3D.new()
	var sphere := SphereMesh.new()
	sphere.radius = 0.16
	sphere.height = 0.32
	mesh.mesh = sphere
	mesh.material_override = shared_shell_mat
	var spawn_pos := player_tank.position + Vector3(0.0, 2.0, 0.0) + dir * 3.8
	mesh.position = spawn_pos
	add_child(mesh)
	projectiles.append({"mesh": mesh, "vel": dir * SHELL_SPEED, "age": 0.0})

	# Namlu ağzı alevi (0.12s sonra otomatik silinir)
	var flash := MeshInstance3D.new()
	var flash_sphere := SphereMesh.new()
	flash_sphere.radius = 0.55
	flash_sphere.height = 1.1
	flash.mesh = flash_sphere
	flash.material_override = shared_shell_mat
	flash.position = spawn_pos
	add_child(flash)
	projectiles.append({"mesh": flash, "vel": Vector3.ZERO, "age": 4.88})

func _physics_process(delta: float) -> void:
	if player_tank == null:
		return

	var throttle := float(Input.is_key_pressed(KEY_W)) - float(Input.is_key_pressed(KEY_S))
	var steer := float(Input.is_key_pressed(KEY_A)) - float(Input.is_key_pressed(KEY_D))
	if Input.is_key_pressed(KEY_ESCAPE):
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE

	speed = move_toward(speed, throttle * 13.5, 6.0 * delta)
	hull_yaw += steer * 0.65 * delta
	var fwd := Vector3(cos(hull_yaw), 0.0, -sin(hull_yaw))
	player_tank.position += fwd * speed * delta
	player_tank.position.x = clampf(player_tank.position.x, -290.0, 290.0)
	player_tank.position.z = clampf(player_tank.position.z, -290.0, 290.0)
	player_tank.rotation.y = hull_yaw
	player_turret.rotation.y = turret_yaw - hull_yaw

	reload_timer = maxf(0.0, reload_timer - delta)
	hit_msg_timer = maxf(0.0, hit_msg_timer - delta)

	# Düşman devriye, ateş ve yeniden doğma yapay zekâsı
	if enemy_tank != null:
		if enemy_hp > 0.0:
			enemy_tank.visible = true
			enemy_tank.position.z += enemy_dir * 6.5 * delta
			if absf(enemy_tank.position.z) > 45.0:
				enemy_dir *= -1.0
			enemy_reload -= delta
			if enemy_reload <= 0.0:
				enemy_reload = 4.5
				var to_player := (player_tank.position - enemy_tank.position).normalized()
				var e_mesh := MeshInstance3D.new()
				var e_sphere := SphereMesh.new()
				e_sphere.radius = 0.15
				e_sphere.height = 0.30
				e_mesh.mesh = e_sphere
				e_mesh.material_override = shared_shell_mat
				e_mesh.position = enemy_tank.position + Vector3(0.0, 2.0, 0.0) + to_player * 3.8
				add_child(e_mesh)
				projectiles.append({"mesh": e_mesh, "vel": (to_player + Vector3(0.0, 0.03, 0.0)) * 520.0, "age": 0.0})
		else:
			enemy_tank.visible = false
			enemy_respawn += delta
			if enemy_respawn >= 4.0:
				enemy_respawn = 0.0
				enemy_hp = 100.0
				enemy_tank.position = Vector3(80.0, 0.0, 0.0)

	# Ele geçirme bölgesi ilerlemesi
	if player_tank.position.distance_to(Vector3.ZERO) <= 25.0:
		capture_progress = minf(100.0, capture_progress + 12.0 * delta)
		if capture_ring != null and capture_progress >= 100.0:
			var mat := capture_ring.material_override as StandardMaterial3D
			if mat != null:
				mat.albedo_color = Color(0.23, 0.62, 1.0)
				mat.emission = Color(0.23, 0.62, 1.0)

	# Mermi balistiği, yerçekimi ve hedef vuruş kontrolü
	for i in range(projectiles.size() - 1, -1, -1):
		var p: Dictionary = projectiles[i]
		p.vel.y -= GRAVITY * delta
		p.mesh.position += p.vel * delta
		p.age += delta
		var proj_pos: Vector3 = p.mesh.position
		var hit_enemy: bool = enemy_tank != null and enemy_hp > 0.0 and proj_pos.distance_to(enemy_tank.position + Vector3(0.0, 1.2, 0.0)) < 3.6
		if hit_enemy:
			enemy_hp = maxf(0.0, enemy_hp - 35.0)
			hit_msg = "DÜŞMAN VURULDU! (Kalan HP: %.0f)" % enemy_hp if enemy_hp > 0.0 else "HEDEF İMHA EDİLDİ!"
			hit_msg_timer = 2.5
			p.mesh.queue_free()
			projectiles.remove_at(i)
		elif p.mesh.position.y <= 0.0 or p.age > 5.0:
			p.mesh.queue_free()
			projectiles.remove_at(i)

	# Kamera güncellemesi
	var target_fov := 22.0 if optic_zoom else 62.0
	camera.fov = lerpf(camera.fov, target_fov, 0.2)
	var look_dir := Vector3(cos(turret_yaw) * cos(gun_pitch), sin(gun_pitch), -sin(turret_yaw) * cos(gun_pitch))
	if optic_zoom:
		var optic_pos := player_tank.position + Vector3(0.0, 2.2, 0.0) + look_dir * 2.2
		camera.position = optic_pos
		camera.look_at(optic_pos + look_dir * 50.0)
	else:
		var cam_pos := player_tank.position + Vector3(0.0, 5.2, 0.0) - look_dir * 13.0
		camera.position = camera.position.lerp(cam_pos, 0.25)
		camera.look_at(player_tank.position + Vector3(0.0, 2.2, 0.0) + look_dir * 25.0)

	hud_label.text = "ARMOR HORIZON 3D | HIZ: %.0f km/h | YÜKLEME: %s | BÖLGE B: %.0f%% | [WASD] Sür · [Fare] Nişan · [Sol Tık] Ateş · [Sağ Tık] Optik%s" % [
		absf(speed) * 3.6,
		"HAZIR" if reload_timer <= 0.0 else "%.1fs" % reload_timer,
		capture_progress,
		"\n" + hit_msg if hit_msg_timer > 0.0 else ""
	]

	if client_peer != null and multiplayer.multiplayer_peer != null and client_peer.get_connection_status() == MultiplayerPeer.CONNECTION_CONNECTED:
		input_seq += 1
		rpc_id(1, &"submit_input", {"sequence": input_seq, "position": player_tank.position, "forward": fwd})
