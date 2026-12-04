extends RefCounted
class_name CombatAuthority

const MAX_RANGE := 1200.0
const VEHICLE_HIT_RADIUS := 5.5
const FIRE_COOLDOWN_MSEC := 500
const MAX_FIRE_INPUTS_PER_SECOND := 10
const MAX_AIM_RATE := 2.0
const MAX_AIM_YAW := 1.2
const MIN_AIM_PITCH := -0.25
const MAX_AIM_PITCH := 0.4
const GRAVITY := 9.80665

var player_authority: PlayerAuthority
var ammunition: Dictionary
var fire_state: Dictionary = {}
var world_authority

func _init(authority, ammunition_data: Array, world = null) -> void:
	player_authority = authority
	world_authority = world
	for ammo in ammunition_data:
		if ammo is Dictionary and ammo.has("id"):
			ammunition[ammo.id] = ammo.duplicate(true)

func add_player(peer_id: int, now_msec: int) -> void:
	fire_state[peer_id] = {
		"last_sequence": -1,
		"last_fire_msec": -FIRE_COOLDOWN_MSEC,
		"last_aim_msec": now_msec,
		"last_aim": Vector2.ZERO,
		"rate_window_msec": now_msec,
		"rate_count": 0
	}

func remove_player(peer_id: int) -> void:
	fire_state.erase(peer_id)

func fire(peer_id: int, input: Dictionary, now_msec: int) -> Dictionary:
	if not player_authority.players.has(peer_id) or not fire_state.has(peer_id):
		return {"accepted": false, "reason": "unknown-player"}
	if not input.has("sequence") or not input.has("ammunition_id") or not input.has("aim"):
		return {"accepted": false, "reason": "invalid-input"}
	if typeof(input.sequence) != TYPE_INT or typeof(input.ammunition_id) != TYPE_STRING:
		return {"accepted": false, "reason": "invalid-input"}
	if typeof(input.aim) != TYPE_VECTOR2:
		return {"accepted": false, "reason": "invalid-input"}

	var state: Dictionary = fire_state[peer_id]
	var sequence: int = input.sequence
	if sequence <= state.last_sequence or sequence - state.last_sequence > 120:
		return {"accepted": false, "reason": "invalid-sequence"}
	var aim: Vector2 = input.aim
	if not is_finite(aim.x) or not is_finite(aim.y):
		return {"accepted": false, "reason": "invalid-aim"}
	if absf(aim.x) > MAX_AIM_YAW or aim.y < MIN_AIM_PITCH or aim.y > MAX_AIM_PITCH:
		return {"accepted": false, "reason": "aim-out-of-bounds"}
	if not ammunition.has(input.ammunition_id):
		return {"accepted": false, "reason": "unknown-ammunition"}

	if now_msec - state.rate_window_msec >= 1000:
		state.rate_window_msec = now_msec
		state.rate_count = 0
	if state.rate_count >= MAX_FIRE_INPUTS_PER_SECOND:
		return {"accepted": false, "reason": "rate-limited"}
	if now_msec - state.last_fire_msec < FIRE_COOLDOWN_MSEC:
		return {"accepted": false, "reason": "cooldown"}

	var aim_elapsed := maxf(float(now_msec - state.last_aim_msec) / 1000.0, 0.001)
	if aim.distance_to(state.last_aim) > MAX_AIM_RATE * aim_elapsed:
		return {"accepted": false, "reason": "aim-rate-exceeded"}

	state.last_sequence = sequence
	state.last_fire_msec = now_msec
	state.last_aim_msec = now_msec
	state.last_aim = aim
	state.rate_count += 1
	fire_state[peer_id] = state

	return _resolve_shot(peer_id, aim, ammunition[input.ammunition_id])

func _resolve_shot(shooter_id: int, aim: Vector2, ammo: Dictionary) -> Dictionary:
	var shooter: Dictionary = player_authority.players[shooter_id]
	var shooter_yaw: float = shooter.yaw
	var origin: Vector3 = shooter.position + Vector3(0.0, 1.5, 0.0)
	var direction := Vector3.FORWARD.rotated(Vector3.UP, shooter_yaw + aim.x)
	direction = direction.rotated(Vector3.RIGHT.rotated(Vector3.UP, shooter_yaw + aim.x), aim.y).normalized()

	var nearest_target := -1
	var nearest_distance := MAX_RANGE
	var nearest_normal := Vector3.ZERO
	for target_id in player_authority.players:
		if target_id == shooter_id:
			continue
		var target: Dictionary = player_authority.players[target_id]
		var center: Vector3 = target.position + Vector3(0.0, 1.5, 0.0)
		var hit_distance := _ray_sphere_distance(origin, direction, center, VEHICLE_HIT_RADIUS)
		if hit_distance >= 0.0 and hit_distance < nearest_distance:
			nearest_target = target_id
			nearest_distance = hit_distance
			nearest_normal = (origin + direction * hit_distance - center).normalized()

	if nearest_target < 0:
		return {"accepted": true, "type": "miss"}
	if world_authority != null:
		var blocker_distance: float = world_authority.raycast_occluders(origin, direction, nearest_distance)
		if blocker_distance >= 0.0 and blocker_distance < nearest_distance:
			return {"accepted": true, "type": "blocked"}

	var target: Dictionary = player_authority.players[nearest_target]
	var local_normal := nearest_normal.rotated(Vector3.UP, -target.yaw)
	var armor_zone := "hull-side"
	if absf(local_normal.z) >= absf(local_normal.x) and local_normal.z < 0.0:
		armor_zone = "hull-front"
	var armor_thickness: float = target.armor.get(armor_zone, target.armor.get("hull-side", 0.0))

	var muzzle_velocity: float = ammo.muzzleVelocity
	var drag: float = float(ammo.get("dragCoefficient", 0.0))
	var impact_speed := muzzle_velocity * exp(-drag * nearest_distance)
	var impact_angle := rad_to_deg(acos(clampf(-direction.dot(nearest_normal), 0.0, 1.0)))
	var effective_penetration: float = float(ammo.normalizedPenetration) * impact_speed / muzzle_velocity
	effective_penetration *= maxf(cos(deg_to_rad(impact_angle)), 0.0)
	var penetrated := effective_penetration >= armor_thickness
	var damaged_module: Dictionary = {}

	if penetrated:
		var modules: Dictionary = target.modules
		if modules.has(armor_zone):
			var module: Dictionary = modules[armor_zone]
			var spall_fraction := clampf((effective_penetration - armor_thickness) / maxf(armor_thickness, 1.0) * 0.45, 0.08, 0.9)
			module.health = maxf(0.0, float(module.health) - spall_fraction * float(module.maxHealth))
			module.state = "destroyed" if module.health <= 0.0 else "damaged"
			modules[armor_zone] = module
			target.modules = modules
			player_authority.players[nearest_target] = target
			damaged_module = {
				"name": armor_zone,
				"health": module.health,
				"state": module.state
			}

	return {
		"accepted": true,
		"type": "impact",
		"target_id": nearest_target,
		"range": nearest_distance,
		"armor_zone": armor_zone,
		"impact_angle": impact_angle,
		"effective_penetration": effective_penetration,
		"penetrated": penetrated,
		"module": damaged_module
	}

func _ray_sphere_distance(origin: Vector3, direction: Vector3, center: Vector3, radius: float) -> float:
	var offset: Vector3 = origin - center
	var projection := offset.dot(direction)
	var discriminant := projection * projection - (offset.length_squared() - radius * radius)
	if discriminant < 0.0:
		return -1.0
	var distance := -projection - sqrt(discriminant)
	if distance < 0.0:
		distance = -projection + sqrt(discriminant)
	return distance if distance >= 0.0 and distance <= MAX_RANGE else -1.0
