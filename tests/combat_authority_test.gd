extends SceneTree

const PlayerAuthorityScript = preload("res://src/server/player_authority.gd")
const CombatAuthorityScript = preload("res://src/server/combat_authority.gd")

func _initialize() -> void:
	var player_authority = PlayerAuthorityScript.new()
	var vehicle := {
		"armor": {"hull-front": 63, "hull-side": 38},
		"modules": {
			"hull-front": {"health": 100.0, "maxHealth": 100.0, "state": "ok"},
			"hull-side": {"health": 100.0, "maxHealth": 100.0, "state": "ok"}
		}
	}
	player_authority.add_player(1, Vector3.ZERO, vehicle)
	player_authority.add_player(2, Vector3(0.0, 0.0, -20.0), vehicle)

	var ammo := {
		"id": "ammo-apcbc-75",
		"muzzleVelocity": 618.0,
		"diameter": 75.0,
		"normalizedPenetration": 92.0,
		"dragCoefficient": 0.00016
	}
	var authority = CombatAuthorityScript.new(player_authority, [ammo])
	authority.add_player(1, 1000)
	authority.add_player(2, 1000)

	var forged_hit := authority.fire(1, {
		"sequence": 1,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2.ZERO,
		"target_id": 999,
		"damage": 1000000,
		"penetrated": true
	}, 1000)
	assert(forged_hit.accepted)
	assert(forged_hit.type == "impact")
	assert(forged_hit.target_id == 2)
	assert(forged_hit.penetrated)
	assert(forged_hit.module.health < 100.0)
	assert(not forged_hit.has("damage"))

	var cooldown_shot := authority.fire(1, {
		"sequence": 2,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2.ZERO
	}, 1100)
	assert(not cooldown_shot.accepted)
	assert(cooldown_shot.reason == "cooldown")

	var second_shot := authority.fire(1, {
		"sequence": 2,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2.ZERO
	}, 1500)
	assert(second_shot.accepted)
	assert(second_shot.module.health < forged_hit.module.health)

	var fast_aim := authority.fire(1, {
		"sequence": 3,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2(1.19, 0.0)
	}, 2000)
	assert(not fast_aim.accepted)
	assert(fast_aim.reason == "aim-rate-exceeded")

	var unknown_ammo := authority.fire(1, {
		"sequence": 3,
		"ammunition_id": "client-invented-ammo",
		"aim": Vector2.ZERO
	}, 2000)
	assert(not unknown_ammo.accepted)
	assert(unknown_ammo.reason == "unknown-ammunition")

	var invalid_aim := authority.fire(1, {
		"sequence": 3,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2(INF, 0.0)
	}, 2000)
	assert(not invalid_aim.accepted)
	assert(invalid_aim.reason == "invalid-aim")

	var no_player := authority.fire(99, {
		"sequence": 1,
		"ammunition_id": "ammo-apcbc-75",
		"aim": Vector2.ZERO
	}, 1600)
	assert(not no_player.accepted)

	print("Combat authority tests passed")
	quit()
