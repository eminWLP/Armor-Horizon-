extends RefCounted
class_name WorldAuthority

const MAX_SIGHT_DISTANCE := 1000.0
const VIEW_DOT_THRESHOLD := 0.70710678

var occluders: Array = []

func _init(world_occluders: Array = []) -> void:
	occluders = world_occluders.duplicate(true)

func blocks_segment(start: Vector3, end: Vector3) -> bool:
	var direction := end - start
	var distance := direction.length()
	if distance <= 0.001:
		return false
	direction /= distance
	return raycast_occluders(start, direction, distance) >= 0.0

func raycast_occluders(origin: Vector3, direction: Vector3, max_distance: float) -> float:
	var nearest := -1.0
	for occluder in occluders:
		if typeof(occluder) != TYPE_DICTIONARY:
			continue
		if not occluder.has("position") or not occluder.has("size"):
			continue
		var box_position := _to_vector3(occluder.position)
		var box_size := _to_vector3(occluder.size)
		var hit_distance := _ray_box_distance(origin, direction, box_position, box_size)
		if hit_distance >= 0.0 and hit_distance <= max_distance:
			if nearest < 0.0 or hit_distance < nearest:
				nearest = hit_distance
	return nearest

func _to_vector3(value: Variant) -> Vector3:
	if typeof(value) == TYPE_VECTOR3:
		return value
	if typeof(value) == TYPE_DICTIONARY and value.has("x") and value.has("y") and value.has("z"):
		return Vector3(float(value.x), float(value.y), float(value.z))
	return Vector3.ZERO

func snapshot_for(observer_id: int, players: Dictionary) -> Dictionary:
	if not players.has(observer_id):
		return {"players": {}}
	var observer: Dictionary = players[observer_id]
	var visible: Dictionary = {}
	for target_id in players:
		var target: Dictionary = players[target_id]
		if target_id != observer_id and not _is_visible(observer, target):
			continue
		visible[target_id] = {
			"position": target.position,
			"yaw": target.yaw
		}
	return {"players": visible}

func _is_visible(observer: Dictionary, target: Dictionary) -> bool:
	var start: Vector3 = observer.position + Vector3(0.0, 1.5, 0.0)
	var end: Vector3 = target.position + Vector3(0.0, 1.5, 0.0)
	var offset := end - start
	var distance := offset.length()
	if distance > MAX_SIGHT_DISTANCE or distance <= 0.001:
		return false
	var forward := Vector3.FORWARD.rotated(Vector3.UP, observer.yaw)
	if forward.dot(offset / distance) < VIEW_DOT_THRESHOLD:
		return false
	return not blocks_segment(start, end)

func _ray_box_distance(origin: Vector3, direction: Vector3, position: Vector3, size: Vector3) -> float:
	var minimum := position - size * 0.5
	var maximum := position + size * 0.5
	var near_distance := 0.0
	var far_distance := INF
	for axis in 3:
		var origin_component := origin[axis]
		var direction_component := direction[axis]
		if absf(direction_component) < 0.000001:
			if origin_component < minimum[axis] or origin_component > maximum[axis]:
				return -1.0
			continue
		var first := (minimum[axis] - origin_component) / direction_component
		var second := (maximum[axis] - origin_component) / direction_component
		if first > second:
			var temporary := first
			first = second
			second = temporary
		near_distance = maxf(near_distance, first)
		far_distance = minf(far_distance, second)
		if near_distance > far_distance:
			return -1.0
	if far_distance < 0.0:
		return -1.0
	return near_distance if near_distance >= 0.0 else far_distance
