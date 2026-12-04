extends Node

const PlayerAuthorityScript = preload("res://src/server/player_authority.gd")
const CombatAuthorityScript = preload("res://src/server/combat_authority.gd")
const WorldAuthorityScript = preload("res://src/server/world_authority.gd")
const SERVER_PORT := 27015
const MAX_PLAYERS := 32
var peer: ENetMultiplayerPeer
var loaded_assets := 0
var world_authority
var player_authority
var combat_authority
var assets_by_id: Dictionary = {}
var default_vehicle: Dictionary = {}
var ammunition_data: Array = []
var snapshot_elapsed := 0.0

func _ready() -> void:
	var asset_paths := [
		"res://data/vehicles/tank-wwii.json",
		"res://data/vehicles/spaag-prototype.json",
		"res://data/ammunition/apcbc-75.json",
		"res://data/ammunition/he-75.json",
		"res://data/maps/wwii-test-range.json"
	]
	for asset_path in asset_paths:
		var asset := _load_asset(asset_path)
		if asset.is_empty():
			push_error("Invalid or missing external asset: %s" % asset_path)
			get_tree().quit(1)
			return
		assets_by_id[asset.id] = asset
		loaded_assets += 1

	default_vehicle = assets_by_id.get("vehicle-medium-tank-m4", {})
	ammunition_data = [
		assets_by_id.get("ammo-apcbc-75", {}),
		assets_by_id.get("ammo-he-75", {})
	]
	if default_vehicle.is_empty() or ammunition_data.has({}):
		push_error("Required vehicle or ammunition data is missing")
		get_tree().quit(1)
		return
	var map_data: Dictionary = assets_by_id.get("map-test-range", {})
	world_authority = WorldAuthorityScript.new(map_data.get("occluders", []))
	player_authority = PlayerAuthorityScript.new(world_authority)
	combat_authority = CombatAuthorityScript.new(player_authority, ammunition_data, world_authority)

	peer = ENetMultiplayerPeer.new()
	var error := peer.create_server(SERVER_PORT, MAX_PLAYERS)
	if error != OK:
		push_error("Could not start server: %s" % error)
		get_tree().quit(1)
		return
	multiplayer.multiplayer_peer = peer
	multiplayer.peer_connected.connect(_connected)
	multiplayer.peer_disconnected.connect(_disconnected)
	print("Armor Horizon server ready on 0.0.0.0:%d, assets=%d" % [SERVER_PORT, loaded_assets])

func _load_asset(asset_path: String) -> Dictionary:
	if not FileAccess.file_exists(asset_path):
		return {}
	var file := FileAccess.open(asset_path, FileAccess.READ)
	if file == null:
		return {}
	var parsed: Variant = JSON.parse_string(file.get_as_text())
	if typeof(parsed) != TYPE_DICTIONARY:
		return {}
	if not parsed.has("id") or typeof(parsed.id) != TYPE_STRING:
		return {}
	if parsed.has("muzzleVelocity"):
		for field in ["muzzleVelocity", "diameter", "normalizedPenetration", "dragCoefficient"]:
			if not parsed.has(field) or not _is_finite_number(parsed[field]):
				return {}
		if float(parsed.muzzleVelocity) <= 0.0 or float(parsed.diameter) <= 0.0:
			return {}
		if float(parsed.normalizedPenetration) < 0.0 or float(parsed.dragCoefficient) < 0.0:
			return {}
	elif parsed.has("armor"):
		if not parsed.has("modules") or typeof(parsed.armor) != TYPE_DICTIONARY or typeof(parsed.modules) != TYPE_DICTIONARY:
			return {}
		if parsed.modules.is_empty() or parsed.armor.is_empty():
			return {}
		for thickness in parsed.armor.values():
			if not _is_finite_number(thickness) or float(thickness) < 0.0:
				return {}
		for module in parsed.modules.values():
			if typeof(module) != TYPE_DICTIONARY:
				return {}
			for field in ["health", "maxHealth"]:
				if not module.has(field) or not _is_finite_number(module[field]):
					return {}
			if float(module.maxHealth) <= 0.0 or float(module.health) < 0.0 or float(module.health) > float(module.maxHealth):
				return {}
			if not module.has("state") or module.state not in ["ok", "damaged", "destroyed"]:
				return {}
	elif parsed.has("occluders"):
		if typeof(parsed.occluders) != TYPE_ARRAY:
			return {}
		for occluder in parsed.occluders:
			if typeof(occluder) != TYPE_DICTIONARY or not occluder.has("position") or not occluder.has("size"):
				return {}
			if typeof(occluder.position) != TYPE_DICTIONARY or typeof(occluder.size) != TYPE_DICTIONARY:
				return {}
			for axis in ["x", "y", "z"]:
				if not occluder.position.has(axis) or not occluder.size.has(axis):
					return {}
				if not _is_finite_number(occluder.position[axis]) or not _is_finite_number(occluder.size[axis]):
					return {}
				if float(occluder.size[axis]) <= 0.0:
					return {}
	return parsed

func _is_finite_number(value: Variant) -> bool:
	if typeof(value) != TYPE_INT and typeof(value) != TYPE_FLOAT:
		return false
	return is_finite(float(value))

func _connected(peer_id: int) -> void:
	var spawn_index: int = player_authority.players.size()
	var spawn_position := Vector3(0.0, 0.0, -float(spawn_index) * 20.0)
	player_authority.add_player(peer_id, spawn_position, default_vehicle)
	combat_authority.add_player(peer_id, Time.get_ticks_msec())
	print("Player %d connected" % peer_id)

func _disconnected(peer_id: int) -> void:
	player_authority.remove_player(peer_id)
	combat_authority.remove_player(peer_id)
	print("Player %d disconnected" % peer_id)

@rpc("any_peer", "call_remote", "unreliable_ordered")
func submit_input(input: Dictionary) -> void:
	var peer_id := multiplayer.get_remote_sender_id()
	player_authority.submit_input(peer_id, input, Time.get_ticks_msec())

@rpc("any_peer", "call_remote", "reliable")
func submit_fire(input: Dictionary) -> void:
	var peer_id := multiplayer.get_remote_sender_id()
	var result: Dictionary = combat_authority.fire(peer_id, input, Time.get_ticks_msec())
	if result.accepted:
		print("Server combat event: %s" % JSON.stringify(result))
		receive_combat_result.rpc_id(peer_id, result)

func _physics_process(delta: float) -> void:
	player_authority.tick(delta, Time.get_ticks_msec())
	snapshot_elapsed += delta
	if snapshot_elapsed >= 0.1:
		snapshot_elapsed = 0.0
		for peer_id in player_authority.players:
			send_snapshot.rpc_id(peer_id, world_authority.snapshot_for(peer_id, player_authority.players))

@rpc("authority", "call_remote", "unreliable_ordered")
func send_snapshot(snapshot: Dictionary) -> void:
	pass

@rpc("authority", "call_remote", "reliable")
func receive_combat_result(result: Dictionary) -> void:
	pass
