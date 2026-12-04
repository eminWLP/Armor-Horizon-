extends Node3D

const SERVER_PORT := 27015

var peer: ENetMultiplayerPeer
var elapsed := 0.0
var requested_fire := false
var finished := false

func _ready() -> void:
	multiplayer.connected_to_server.connect(_connected)
	multiplayer.connection_failed.connect(_failed)
	peer = ENetMultiplayerPeer.new()
	var error := peer.create_client("127.0.0.1", SERVER_PORT)
	if error != OK:
		push_error("Network test client could not start: %s" % error)
		get_tree().quit(1)
		return
	multiplayer.multiplayer_peer = peer

func _process(delta: float) -> void:
	elapsed += delta
	if elapsed > 8.0 and not finished:
		push_error("Network test timed out waiting for authoritative combat result")
		get_tree().quit(1)

func _connected() -> void:
	print("Network test client connected")

func _failed() -> void:
	push_error("Network test client failed to connect")
	get_tree().quit(1)

@rpc("any_peer", "call_remote", "unreliable_ordered")
func submit_input(_input: Dictionary) -> void:
	pass

@rpc("any_peer", "call_remote", "reliable")
func submit_fire(_input: Dictionary) -> void:
	pass

@rpc("authority", "call_remote", "unreliable_ordered")
func send_snapshot(snapshot: Dictionary) -> void:
	if requested_fire or not snapshot.has("players") or typeof(snapshot.players) != TYPE_DICTIONARY:
		return
	if snapshot.players.size() < 2:
		return
	var own_id := multiplayer.get_unique_id()
	if not snapshot.players.has(own_id):
		return
	var own_state: Dictionary = snapshot.players[own_id]
	if absf(own_state.position.z) > 0.001:
		return
	requested_fire = true
	submit_fire.rpc({
		"sequence": 1,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2.ZERO,
		"target_id": -999,
		"damage": 999999
	})

@rpc("authority", "call_remote", "reliable")
func receive_combat_result(result: Dictionary) -> void:
	assert(result.get("accepted", false))
	assert(result.get("type") == "impact")
	assert(result.get("target_id", -1) != -999)
	print("Network combat test passed: server resolved target and impact")
	finished = true
	get_tree().quit()
