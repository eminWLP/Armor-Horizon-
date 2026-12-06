extends Node

const SERVER_PORT := 27015
const MAX_PLAYERS := 32
const MAX_CONNECTIONS_PER_IP := 2
const MAX_SPEED_MPS := 22.0
const MAP_HALF_EXTENT := 300.0

var peer: ENetMultiplayerPeer
var loaded_assets := 0
var peers := {}
var ip_counts := {}
var sim_tick := 0
var log_elapsed := 0.0

func _ready() -> void:
	Engine.physics_ticks_per_second = 30
	var asset_paths := [
		"res://data/vehicles/tank-wwii.json",
		"res://data/vehicles/heavy-tank-tiger.json",
		"res://data/vehicles/tank-destroyer-m18.json",
		"res://data/vehicles/spaag-prototype.json",
		"res://data/vehicles/spg-m7-priest.json",
		"res://data/vehicles/mbt-leopard2a6.json",
		"res://data/vehicles/mbt-m1a2-abrams.json",
		"res://data/vehicles/ifv-bradley-m3.json",
		"res://data/vehicles/mbt-t55a.json",
		"res://data/vehicles/mbt-m60a1.json",
		"res://data/ammunition/apcbc-75.json",
		"res://data/ammunition/he-75.json",
		"res://data/ammunition/he-105-howitzer.json",
		"res://data/ammunition/atgm-tow2.json",
		"res://data/ammunition/apfsds-120-dm53.json",
		"res://data/ammunition/apfsds-120-m829a2.json",
		"res://data/ammunition/apds-105.json",
		"res://data/maps/wwii-test-range.json",
		"res://data/maps/fulda-frontline.json",
		"res://data/maps/sinai-coldwar.json",
		"res://data/ammunition/apcr-76.json",
		"res://data/ammunition/apcbc-88.json",
		"res://data/ammunition/autocannon-20.json"
	]
	for asset_path in asset_paths:
		if not _validate_asset(asset_path):
			push_error("Invalid or missing external asset: %s" % asset_path)
			get_tree().quit(1)
			return
		loaded_assets += 1

	# Doğrudan test betiği olarak sahne ağacı dışında yüklendiyse ENet başlatma
	if is_inside_tree() and (DisplayServer.get_name() == "headless" or OS.has_feature("dedicated_server")):
		_start_enet_server()

func _start_enet_server() -> void:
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
	if not parsed.has("id") or not parsed.has("schemaVersion"):
		return false
	return true

func register_peer(peer_id: int, ip: String = "127.0.0.1") -> bool:
	var current_ip_count := int(ip_counts.get(ip, 0))
	if peers.size() >= MAX_PLAYERS or current_ip_count >= MAX_CONNECTIONS_PER_IP:
		return false
	ip_counts[ip] = current_ip_count + 1
	peers[peer_id] = {
		"ip": ip,
		"position": Vector3.ZERO,
		"forward": Vector3.FORWARD,
		"last_input_tick": 0,
		"last_time_ms": Time.get_ticks_msec(),
		"move_budget_m": MAX_SPEED_MPS * 0.25
	}
	return true

func _connected(peer_id: int) -> void:
	var remote_ip := "unknown"
	if peer != null:
		var enet_peer := peer.get_peer(peer_id)
		if enet_peer != null:
			remote_ip = enet_peer.get_remote_address()
	if not register_peer(peer_id, remote_ip):
		if peer != null:
			peer.disconnect_peer(peer_id)
		return
	print("Player %d connected from %s" % [peer_id, remote_ip])

func _disconnected(peer_id: int) -> void:
	if peers.has(peer_id):
		var ip: String = peers[peer_id].ip
		var next_count := maxi(0, int(ip_counts.get(ip, 1)) - 1)
		if next_count == 0:
			ip_counts.erase(ip)
		else:
			ip_counts[ip] = next_count
		peers.erase(peer_id)
	print("Player %d disconnected" % peer_id)

func validate_and_apply_input(peer_id: int, input: Dictionary, now_ms: int = -1) -> bool:
	if not peers.has(peer_id):
		return false

	var sequence := int(input.get("sequence", -1))
	if sequence <= peers[peer_id].last_input_tick:
		return false
	if not input.has("position") or not input.has("forward"):
		return false
	if typeof(input.position) != TYPE_VECTOR3 or typeof(input.forward) != TYPE_VECTOR3:
		return false

	var position: Vector3 = input.position
	var forward: Vector3 = input.forward

	# AUDIT K4: NaN / Inf ve sıfır vektör reddedilir
	if not position.is_finite() or not forward.is_finite():
		return false
	if forward.length_squared() < 0.0001:
		return false
	if absf(position.x) > MAP_HALF_EXTENT or absf(position.z) > MAP_HALF_EXTENT or absf(position.y) > 50.0:
		return false

	var current_ms: int = now_ms if now_ms >= 0 else Time.get_ticks_msec()
	var elapsed_sec: float = maxf(0.0, float(current_ms - int(peers[peer_id].last_time_ms)) / 1000.0)
	var max_budget: float = MAX_SPEED_MPS * 0.25
	var budget: float = minf(max_budget, float(peers[peer_id].get("move_budget_m", max_budget)) + MAX_SPEED_MPS * elapsed_sec)
	var previous_position: Vector3 = peers[peer_id].position
	var step_dist: float = position.distance_to(previous_position)
	if step_dist > budget:
		return false

	peers[peer_id]["position"] = position
	peers[peer_id]["forward"] = forward.normalized()
	peers[peer_id]["last_input_tick"] = sequence
	peers[peer_id]["last_time_ms"] = current_ms
	peers[peer_id]["move_budget_m"] = budget - step_dist
	return true

var submit_input_count: int = 0

@rpc("any_peer", "call_remote", "unreliable_ordered")
func submit_input(input: Dictionary) -> void:
	submit_input_count += 1
	var peer_id := multiplayer.get_remote_sender_id()
	validate_and_apply_input(peer_id, input)

func validate_and_apply_fire(peer_id: int, direction: Vector3, now_ms: int = -1) -> bool:
	if not peers.has(peer_id):
		return false
	if not direction.is_finite() or direction.length_squared() < 0.0001:
		return false
	var current_ms: int = now_ms if now_ms >= 0 else Time.get_ticks_msec()
	var last_fire_ms: int = int(peers[peer_id].get("last_fire_ms", -10000))
	if current_ms - last_fire_ms < 5000:
		return false
	peers[peer_id]["last_fire_ms"] = current_ms
	peers[peer_id]["forward"] = direction.normalized()
	return true

@rpc("any_peer", "call_remote", "reliable")
func submit_fire(direction: Vector3) -> void:
	var peer_id := multiplayer.get_remote_sender_id()
	validate_and_apply_fire(peer_id, direction)

func validate_and_apply_extinguish(peer_id: int) -> bool:
	if not peers.has(peer_id):
		return false
	var charges: int = int(peers[peer_id].get("extinguisher_charges", 2))
	var fire_ticks: int = int(peers[peer_id].get("fire_ticks", 0))
	if fire_ticks <= 0 or charges <= 0:
		return false
	peers[peer_id]["fire_ticks"] = 0
	peers[peer_id]["extinguisher_charges"] = charges - 1
	return true

@rpc("any_peer", "call_remote", "reliable")
func submit_extinguish() -> void:
	var peer_id := multiplayer.get_remote_sender_id()
	validate_and_apply_extinguish(peer_id)

@rpc("authority", "call_remote", "unreliable_ordered")
func sync_world_state(_snapshot: Dictionary) -> void:
	return

@rpc("authority", "call_remote", "reliable")
func sync_impact_event(_event: Dictionary) -> void:
	return

func compute_ricochet_probability(effective_angle_deg: float, projectile_diameter: float, armor_thickness: float) -> float:
	if not is_finite(effective_angle_deg) or not is_finite(projectile_diameter) or not is_finite(armor_thickness):
		return 0.0
	if armor_thickness > 0.0 and projectile_diameter >= 7.0 * armor_thickness:
		return 0.0
	if effective_angle_deg <= 70.0:
		return 0.0
	return clampf((effective_angle_deg - 70.0) / 19.0, 0.0, 0.95)

func compute_de_marre_penetration(caliber_mm: float, mass_kg: float, impact_speed: float, k: float = 2000.0) -> float:
	if caliber_mm <= 0.0 or mass_kg <= 0.0 or impact_speed <= 0.0 or k <= 0.0:
		return 0.0
	var term := (impact_speed * sqrt(mass_kg)) / (k * pow(caliber_mm / 100.0, 0.75))
	if not is_finite(term) or term <= 0.0:
		return 0.0
	return 100.0 * pow(term, 1.0 / 0.7)

func compute_lanz_odermatt_penetration(length_mm: float, diameter_mm: float, density_kgm3: float, impact_speed: float, angle_deg: float = 0.0) -> float:
	if length_mm <= 0.0 or diameter_mm <= 0.0 or density_kgm3 <= 0.0 or impact_speed <= 0.0:
		return 0.0
	var b0 := 0.283
	var b1 := 0.0656
	var m := -0.224
	var a := 0.994
	var b_coef := -24965.2 / density_kgm3
	var phi := deg_to_rad(clampf(angle_deg, 0.0, 89.0))
	var cos_phi := maxf(0.0001, cos(phi))
	var v_km := maxf(0.05, impact_speed / 1000.0)
	var aspect := length_mm / diameter_mm
	return a * length_mm * (1.0 / tanh(b0 + b1 * aspect)) * pow(cos_phi, m) * sqrt(density_kgm3 / 7850.0) * exp(b_coef / (v_km * v_km))

func _physics_process(delta: float) -> void:
	sim_tick += 1
	if peer != null and multiplayer.has_multiplayer_peer() and peers.size() > 0:
		var state_out := {}
		for pid in peers.keys():
			state_out[pid] = {
				"position": peers[pid].position,
				"forward": peers[pid].forward
			}
		sync_world_state.rpc({"tick": sim_tick, "peers": state_out})
	log_elapsed += delta
	if log_elapsed >= 1.0:
		log_elapsed = 0.0
		print("Server tick=%d peers=%d submit_input_count=%d" % [sim_tick, peers.size(), submit_input_count])
