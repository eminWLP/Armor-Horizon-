extends Node3D

const SERVER_PORT := 27015
const MAX_PLAYERS := 32

var peers := {}
var server_peer: ENetMultiplayerPeer
var server_mode := false
var elapsed := 0.0

func _ready() -> void:
	server_mode = DisplayServer.get_name() == "headless" or OS.has_feature("dedicated_server")
	if server_mode:
		_start_server()
	else:
		_build_world()

func _build_world() -> void:
	var ground := CSGBox3D.new()
	ground.size = Vector3(3000.0, 2.0, 3000.0)
	ground.position = Vector3(0.0, -1.0, 0.0)
	ground.material = StandardMaterial3D.new()
	ground.material.albedo_color = Color(0.28, 0.31, 0.24)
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

	var camera := Camera3D.new()
	camera.current = true
	camera.position = Vector3(18.0, 12.0, 18.0)
	camera.look_at(Vector3.ZERO)
	add_child(camera)

	var tank := _make_tank(Color(0.24, 0.31, 0.20))
	tank.position = Vector3(-35.0, 1.0, -20.0)
	add_child(tank)

	var target := _make_tank(Color(0.36, 0.30, 0.24))
	target.position = Vector3(35.0, 1.0, 20.0)
	target.rotation.y = PI
	add_child(target)

	var label := Label.new()
	label.text = "ARMOR HORIZON - MVP\nWASD: camera position  |  Server-authoritative combat simulation"
	label.position = Vector2(24.0, 24.0)
	add_child(label)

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
	barrel.position = Vector3(0.0, 2.0, 7.0)
	barrel.rotation_degrees.x = 90.0
	barrel.material = StandardMaterial3D.new()
	barrel.material.albedo_color = tank_color
	root.add_child(barrel)
	return root

func _start_server() -> void:
	server_peer = ENetMultiplayerPeer.new()
	var error := server_peer.create_server(SERVER_PORT, MAX_PLAYERS)
	if error != OK:
		push_error("Could not start authoritative server: %s" % error)
		get_tree().quit(1)
		return
	multiplayer.multiplayer_peer = server_peer
	multiplayer.peer_connected.connect(_peer_connected)
	multiplayer.peer_disconnected.connect(_peer_disconnected)
	print("Armor Horizon authoritative server listening on 0.0.0.0:%d" % SERVER_PORT)

func _peer_connected(peer_id: int) -> void:
	peers[peer_id] = {
		"position": Vector3.ZERO,
		"forward": Vector3.FORWARD,
		"last_input_tick": 0
	}
	print("Authorized peer connected: %d" % peer_id)

func _peer_disconnected(peer_id: int) -> void:
	peers.erase(peer_id)
	print("Peer disconnected: %d" % peer_id)

@rpc("any_peer", "call_remote", "reliable")
func submit_input(input: Dictionary) -> void:
	var peer_id := multiplayer.get_remote_sender_id()
	if not peers.has(peer_id):
		return

	var sequence := int(input.get("sequence", -1))
	if sequence <= peers[peer_id].last_input_tick:
		return
	if not input.has("position") or not input.has("forward"):
		return

	var position: Vector3 = input.position
	var forward: Vector3 = input.forward
	var previous_position: Vector3 = peers[peer_id].position
	if position.distance_to(previous_position) > 8.0:
		return
	peers[peer_id].position = position
	peers[peer_id].forward = forward.normalized()
	peers[peer_id].last_input_tick = sequence

func _process(delta: float) -> void:
	if server_mode:
		elapsed += delta
		if elapsed >= 1.0:
			elapsed = 0.0
			print("Server tick=%d peers=%d" % [Engine.get_frames_drawn(), peers.size()])
