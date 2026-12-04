extends SceneTree

const AuthorityScript = preload("res://src/server/player_authority.gd")

func _initialize() -> void:
	var authority = AuthorityScript.new()
	authority.add_player(1)

	assert(not authority.submit_input(99, {"sequence": 1, "move": Vector2.RIGHT, "turn": 0.0}, 1000))
	assert(not authority.submit_input(1, {"sequence": 1, "position": Vector3(1000, 0, 0), "forward": Vector3.FORWARD}, 1000))
	assert(authority.submit_input(1, {"sequence": 1, "move": Vector2.RIGHT, "turn": 0.0}, 1000))
	authority.tick(1.0, 1016)
	var first_position: Vector3 = authority.snapshot()[1].position
	assert(is_equal_approx(first_position.length(), AuthorityScript.MAX_MOVE_SPEED * 0.1))

	assert(not authority.submit_input(1, {"sequence": 1, "move": Vector2.RIGHT, "turn": 0.0}, 1020))
	assert(not authority.submit_input(1, {"sequence": 200, "move": Vector2.RIGHT, "turn": 0.0}, 1020))
	assert(not authority.submit_input(1, {"sequence": 2, "move": Vector2(INF, 0.0), "turn": 0.0}, 1020))

	authority.tick(0.016, 1300)
	var stopped_position: Vector3 = authority.snapshot()[1].position
	assert(stopped_position.distance_to(first_position) < 0.0001)

	for sequence in range(2, 62):
		authority.submit_input(1, {"sequence": sequence, "move": Vector2.RIGHT, "turn": 0.0}, 2000)
	assert(not authority.submit_input(1, {"sequence": 62, "move": Vector2.RIGHT, "turn": 0.0}, 2000))

	print("Server authority tests passed")
	quit()
