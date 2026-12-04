extends Node3D

const SERVER_PORT := 27015

var client_peer: ENetMultiplayerPeer
var camera: Camera3D
var status_label: Label
var vehicles: Dictionary = {}
var input_sequence := 0
var fire_sequence := 0
var last_combat_message := "No server connection"

func _ready() -> void:
	_setup_input()
	_build_world()
	_connect_from_arguments()

func _build_world() -> void:
	var ground := CSGBox3D.new()
	ground.size = Vector3(3000.0, 2.0, 3000.0)
	ground.position = Vector3(0.0, -1.0, 0.0)
	ground.material = StandardMaterial3D.new()
	ground.material.albedo_color = Color(0.28, 0.31, 0.24)
	add_child(ground)

	var environment_node := WorldEnvironment.new()
	var environment := Environment.new()
	environment.background_mode = Environment.BG_COLOR
	environment.background_color = Color(0.42, 0.58, 0.72)
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color(0.55, 0.62, 0.68)
	environment.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	environment_node.environment = environment
	add_child(environment_node)

	var sun := DirectionalLight3D.new()
	sun.position = Vector3(0.0, 80.0, 0.0)
	sun.rotation_degrees = Vector3(-55.0, -35.0, 0.0)
	sun.shadow_enabled = true
	add_child(sun)

	camera = Camera3D.new()
	camera.current = true
	camera.position = Vector3(18.0, 12.0, 18.0)
	add_child(camera)
	camera.look_at(Vector3.ZERO)

	var ui := CanvasLayer.new()
	var panel := PanelContainer.new()
	panel.position = Vector2(18.0, 18.0)
	panel.custom_minimum_size = Vector2(420.0, 110.0)
	ui.add_child(panel)
	status_label = Label.new()
	status_label.text = "ARMOR HORIZON\nUse -- --connect=HOST to join the authoritative server.\nWASD: drive | Q/E: turn | Space: fire"
	panel.add_child(status_label)
	add_child(ui)

	_load_occluders_for_preview()

func _load_occluders_for_preview() -> void:
	var file := FileAccess.open("res://data/maps/wwii-test-range.json", FileAccess.READ)
	if file == null:
		return
	var parsed: Variant = JSON.parse_string(file.get_as_text())
	if typeof(parsed) != TYPE_DICTIONARY or not parsed.has("occluders"):
		return
	for occluder in parsed.occluders:
		if typeof(occluder) != TYPE_DICTIONARY or not occluder.has("position") or not occluder.has("size"):
			continue
		var bunker := CSGBox3D.new()
		bunker.position = Vector3(occluder.position.x, occluder.position.y, occluder.position.z)
		bunker.size = Vector3(occluder.size.x, occluder.size.y, occluder.size.z)
		bunker.material = StandardMaterial3D.new()
		bunker.material.albedo_color = Color(0.34, 0.32, 0.29)
		add_child(bunker)

func _setup_input() -> void:
	_add_key_action("move_forward", KEY_W)
	_add_key_action("move_back", KEY_S)
	_add_key_action("move_left", KEY_A)
	_add_key_action("move_right", KEY_D)
	_add_key_action("turn_left", KEY_Q)
	_add_key_action("turn_right", KEY_E)
	_add_key_action("fire", KEY_SPACE)

func _add_key_action(action_name: String, keycode: Key) -> void:
	if not InputMap.has_action(action_name):
		InputMap.add_action(action_name)
	var event := InputEventKey.new()
	event.physical_keycode = keycode
	InputMap.action_add_event(action_name, event)

func _connect_from_arguments() -> void:
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("--connect="):
			_connect_to_server(argument.trim_prefix("--connect="))
			return

func _connect_to_server(host: String) -> void:
	client_peer = ENetMultiplayerPeer.new()
	var error := client_peer.create_client(host, SERVER_PORT)
	if error != OK:
		status_label.text = "Could not connect: %s" % error
		return
	multiplayer.multiplayer_peer = client_peer
	multiplayer.connected_to_server.connect(_on_connected)
	multiplayer.connection_failed.connect(_on_connection_failed)
	multiplayer.server_disconnected.connect(_on_server_disconnected)
	status_label.text = "Connecting to %s:%d..." % [host, SERVER_PORT]

func _on_connected() -> void:
	status_label.text = "Connected. WASD: drive | Q/E: turn | Space: fire"

func _on_connection_failed() -> void:
	status_label.text = "Connection failed"

func _on_server_disconnected() -> void:
	status_label.text = "Server disconnected"
	_clear_vehicles()

func _physics_process(_delta: float) -> void:
	if client_peer == null or client_peer.get_connection_status() != MultiplayerPeer.CONNECTION_CONNECTED:
		return
	var movement := Input.get_vector("move_left", "move_right", "move_forward", "move_back")
	var turn := Input.get_axis("turn_left", "turn_right")
	input_sequence += 1
	submit_input.rpc({
		"sequence": input_sequence,
		"move": movement,
		"turn": turn
	})
	if Input.is_action_just_pressed("fire"):
		fire_sequence += 1
		submit_fire.rpc({
			"sequence": fire_sequence,
			"ammunition_id": "ammo-apcbc-75",
			"aim": Vector2.ZERO
		})

@rpc("any_peer", "call_remote", "unreliable_ordered")
func submit_input(_input: Dictionary) -> void:
	pass

@rpc("any_peer", "call_remote", "reliable")
func submit_fire(_input: Dictionary) -> void:
	pass

@rpc("authority", "call_remote", "unreliable_ordered")
func send_snapshot(snapshot: Dictionary) -> void:
	if not snapshot.has("players") or typeof(snapshot.players) != TYPE_DICTIONARY:
		return
	var visible_ids: Dictionary = {}
	for peer_id in snapshot.players:
		var state: Dictionary = snapshot.players[peer_id]
		if not state.has("position") or not state.has("yaw"):
			continue
		visible_ids[peer_id] = true
		var vehicle: Node3D = vehicles.get(peer_id)
		if vehicle == null:
			vehicle = _make_tank(Color(0.24, 0.31, 0.20) if int(peer_id) == multiplayer.get_unique_id() else Color(0.36, 0.30, 0.24))
			vehicles[peer_id] = vehicle
			add_child(vehicle)
		vehicle.position = state.position
		vehicle.rotation.y = float(state.yaw)

	for peer_id in vehicles.keys():
		if not visible_ids.has(peer_id):
			vehicles[peer_id].queue_free()
			vehicles.erase(peer_id)

	var local_id := multiplayer.get_unique_id()
	if vehicles.has(local_id):
		var local_position: Vector3 = vehicles[local_id].position
		camera.position = local_position + Vector3(18.0, 12.0, 18.0)
		camera.look_at(local_position)

@rpc("authority", "call_remote", "reliable")
func receive_combat_result(result: Dictionary) -> void:
	if not result.get("accepted", false):
		last_combat_message = "Shot rejected: %s" % result.get("reason", "invalid")
	elif result.get("type") == "impact":
		last_combat_message = "Impact: %s, penetration: %s" % [result.get("armor_zone", "armor"), result.get("penetrated", false)]
	else:
		last_combat_message = str(result.get("type", "miss")).capitalize()
	status_label.text = "Connected. WASD: drive | Q/E: turn | Space: fire\n%s" % last_combat_message

func _clear_vehicles() -> void:
	for vehicle in vehicles.values():
		vehicle.queue_free()
	vehicles.clear()

func _make_tank(tank_color: Color) -> Node3D:
	var root := Node3D.new()
	var hull := CSGBox3D.new()
	hull.size = Vector3(8.0, 2.2, 11.0)
	hull.material = StandardMaterial3D.new()
	hull.material.albedo_color = tank_color
	root.add_child(hull)

	var turret := CSGCylinder3D.new()
	turret.radius = 3.2
	turret.height = 1.8
	turret.position = Vector3(0.0, 2.0, 0.0)
	turret.material = StandardMaterial3D.new()
	turret.material.albedo_color = tank_color
	root.add_child(turret)

	var barrel := CSGCylinder3D.new()
	barrel.radius = 0.32
	barrel.height = 8.0
	barrel.position = Vector3(0.0, 2.0, -7.0)
	barrel.rotation_degrees.x = 90.0
	barrel.material = StandardMaterial3D.new()
	barrel.material.albedo_color = tank_color
	root.add_child(barrel)
	return root
