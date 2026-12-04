extends Node

const SERVER_PORT := 27015
const MAX_PLAYERS := 32
var peer: ENetMultiplayerPeer
var loaded_assets := 0

func _ready() -> void:
	var asset_paths := [
		"res://data/vehicles/tank-wwii.json",
		"res://data/vehicles/spaag-prototype.json",
		"res://data/ammunition/apcbc-75.json",
		"res://data/ammunition/he-75.json",
		"res://data/maps/wwii-test-range.json"
	]
	for asset_path in asset_paths:
		if not _validate_asset(asset_path):
			push_error("Invalid or missing external asset: %s" % asset_path)
			get_tree().quit(1)
			return
		loaded_assets += 1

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

func _validate_asset(asset_path: String) -> bool:
	if not FileAccess.file_exists(asset_path):
		return false
	var file := FileAccess.open(asset_path, FileAccess.READ)
	if file == null:
		return false
	var parsed: Variant = JSON.parse_string(file.get_as_text())
	if typeof(parsed) != TYPE_DICTIONARY:
		return false
	if not parsed.has("id"):
		return false
	return true

func _connected(peer_id: int) -> void:
	print("Player %d connected" % peer_id)

func _disconnected(peer_id: int) -> void:
	print("Player %d disconnected" % peer_id)
