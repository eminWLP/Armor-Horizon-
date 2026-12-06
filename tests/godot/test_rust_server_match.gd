extends SceneTree

var ws := WebSocketPeer.new()
var started := false
var joined := false
var welcomed := false
var got_state := false
var elapsed_ms := 0
var target_port := "18093"

func _init() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--port="):
			target_port = arg.substr(7)

func _process(delta: float) -> bool:
	if not started:
		started = true
		var err := ws.connect_to_url("ws://127.0.0.1:%s" % target_port)
		if err != OK:
			push_error("Godot WebSocket bağlantı hatası: %d" % err)
			quit(1)
			return true
	elapsed_ms += int(delta * 1000.0)
	if elapsed_ms > 3000:
		push_error("Godot Rust sunucu maç testi zaman aşımına uğradı: state=%d joined=%s code=%d reason=%s" % [ws.get_ready_state(), str(joined), ws.get_close_code(), ws.get_close_reason()])
		quit(1)
		return true

	ws.poll()
	var state := ws.get_ready_state()
	if state == WebSocketPeer.STATE_OPEN:
		if not joined:
			joined = true
			ws.send_text(JSON.stringify({
				"type": "join",
				"vehicleId": "vehicle-medium-tank-m4",
				"team": "allies",
				"playerName": "Godot47Tester"
			}))
		while ws.get_available_packet_count() > 0:
			var raw := ws.get_packet().get_string_from_utf8()
			var parsed = JSON.parse_string(raw)
			if typeof(parsed) == TYPE_DICTIONARY:
				var msg_type: String = str(parsed.get("type", ""))
				if msg_type == "welcome":
					welcomed = true
					ws.send_text(JSON.stringify({
						"type": "control",
						"throttle": 0.6,
						"steer": 0.0,
						"aimYaw": 0.0,
						"aimPitch": 0.01,
						"fire": true,
						"smoke": true
					}))
					ws.send_text(JSON.stringify({
						"type": "select_respawn",
						"vehicleTemplateId": "vehicle-heavy-tank-tiger"
					}))
				elif msg_type == "state" and welcomed:
					got_state = true
					print("GODOT 4.7 RUST SERVER MATCH PASSED")
					ws.close()
					quit(0)
					return true
	elif state == WebSocketPeer.STATE_CLOSED and joined and not got_state:
		push_error("Godot WebSocket beklenmedik şekilde kapandı: code=%d reason=%s" % [ws.get_close_code(), ws.get_close_reason()])
		quit(1)
		return true
	return false
