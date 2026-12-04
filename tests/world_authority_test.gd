extends SceneTree

const WorldAuthorityScript = preload("res://src/server/world_authority.gd")

func _initialize() -> void:
	var world = WorldAuthorityScript.new([{
		"position": Vector3(0.0, 2.0, -20.0),
		"size": Vector3(10.0, 4.0, 2.0)
	}])
	var players := {
		1: {"position": Vector3.ZERO, "yaw": 0.0},
		2: {"position": Vector3(0.0, 0.0, -10.0), "yaw": 0.0},
		3: {"position": Vector3(0.0, 0.0, -30.0), "yaw": 0.0},
		4: {"position": Vector3(20.0, 0.0, -10.0), "yaw": 0.0}
	}

	var snapshot: Dictionary = world.snapshot_for(1, players)
	assert(snapshot.players.has(1))
	assert(snapshot.players.has(2))
	assert(not snapshot.players.has(3))
	assert(not snapshot.players.has(4))
	assert(world.raycast_occluders(Vector3.ZERO, Vector3.FORWARD, 100.0) >= 0.0)
	assert(world.raycast_occluders(Vector3.ZERO, Vector3.RIGHT, 100.0) < 0.0)

	print("World visibility tests passed")
	quit()
