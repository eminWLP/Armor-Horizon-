extends RefCounted
class_name PlayerAuthority

const MAX_INPUTS_PER_SECOND := 60
const MAX_SEQUENCE_GAP := 120
const MAX_MOVE_SPEED := 6.0
const MAX_TURN_RATE := 1.5
const INPUT_TIMEOUT_MSEC := 250
const WORLD_LIMIT := 1500.0

var players: Dictionary = {}
var world_authority

func _init(world = null) -> void:
	world_authority = world

func add_player(peer_id: int, spawn_position := Vector3.ZERO, vehicle_data: Dictionary = {}) -> void:
	players[peer_id] = {
		"position": spawn_position,
		"yaw": 0.0,
		"armor": vehicle_data.get("armor", {}).duplicate(true),
		"modules": vehicle_data.get("modules", {}).duplicate(true),
		"move": Vector2.ZERO,
		"turn": 0.0,
		"last_sequence": -1,
		"last_input_msec": 0,
		"rate_window_msec": 0,
		"rate_count": 0
	}

func remove_player(peer_id: int) -> void:
	players.erase(peer_id)

func submit_input(peer_id: int, input: Dictionary, now_msec: int) -> bool:
	if not players.has(peer_id):
		return false
	if not input.has("sequence") or not input.has("move") or not input.has("turn"):
		return false
	if typeof(input.sequence) != TYPE_INT or typeof(input.move) != TYPE_VECTOR2:
		return false
	if typeof(input.turn) != TYPE_FLOAT and typeof(input.turn) != TYPE_INT:
		return false
	if not is_finite(float(input.turn)):
		return false

	var player: Dictionary = players[peer_id]
	var sequence: int = input.sequence
	if sequence <= player.last_sequence or sequence - player.last_sequence > MAX_SEQUENCE_GAP:
		return false

	if now_msec - player.rate_window_msec >= 1000:
		player.rate_window_msec = now_msec
		player.rate_count = 0
	if player.rate_count >= MAX_INPUTS_PER_SECOND:
		return false

	var movement: Vector2 = input.move
	if not is_finite(movement.x) or not is_finite(movement.y):
		return false
	player.move = movement.limit_length(1.0)
	player.turn = clampf(float(input.turn), -1.0, 1.0)
	player.last_sequence = sequence
	player.last_input_msec = now_msec
	player.rate_count += 1
	players[peer_id] = player
	return true

func tick(delta: float, now_msec: int) -> void:
	var safe_delta := clampf(delta, 0.0, 0.1)
	for peer_id in players:
		var player: Dictionary = players[peer_id]
		if now_msec - player.last_input_msec > INPUT_TIMEOUT_MSEC:
			player.move = Vector2.ZERO
			player.turn = 0.0

		player.yaw += player.turn * MAX_TURN_RATE * safe_delta
		var local_direction := Vector3(player.move.x, 0.0, player.move.y)
		var world_direction := local_direction.rotated(Vector3.UP, player.yaw)
		var next_position: Vector3 = player.position + world_direction * MAX_MOVE_SPEED * safe_delta
		if world_authority == null or not world_authority.blocks_segment(
			player.position + Vector3(0.0, 1.0, 0.0),
			next_position + Vector3(0.0, 1.0, 0.0)
		):
			player.position = next_position
		player.position.x = clampf(player.position.x, -WORLD_LIMIT, WORLD_LIMIT)
		player.position.z = clampf(player.position.z, -WORLD_LIMIT, WORLD_LIMIT)
		players[peer_id] = player

func snapshot() -> Dictionary:
	var result: Dictionary = {}
	for peer_id in players:
		var player: Dictionary = players[peer_id]
		result[peer_id] = {
			"position": player.position,
			"yaw": player.yaw
		}
	return result
