extends Node

signal players_changed(players: Array)
signal entered
signal combat_changed(data: Dictionary)
signal failed

var socket := WebSocketPeer.new()
var character_id := ""
var character := {}
var connected := false
var _ticket := ""
var _deadline := 0
var _last := Vector2.ZERO
var _last_send := 0
const TIMEOUT_MS := 15000
const SNAPSHOT_TIMEOUT_MS := 60000

func join(endpoint: String, ticket: String, character: String) -> void:
	character_id = character
	_ticket = ticket
	# At 20 Hz, a busy plaza can exceed the default 64 KiB while the browser
	# compiles its first shaders. Bound the backlog and apply only its newest snapshot.
	socket.inbound_buffer_size = 4 * 1024 * 1024
	_deadline = Time.get_ticks_msec() + TIMEOUT_MS
	if socket.connect_to_url(endpoint) != OK:
		_fail()

func _process(_delta: float) -> void:
	if not _deadline:
		return
	socket.poll()
	# A slow first draw may leave valid snapshots queued in the browser.
	var timed_out := Time.get_ticks_msec() > _deadline and socket.get_available_packet_count() == 0
	if socket.get_ready_state() == WebSocketPeer.STATE_CLOSED or timed_out:
		_fail()
		return
	if socket.get_ready_state() != WebSocketPeer.STATE_OPEN:
		return
	if not _ticket.is_empty():
		_send({"type": "authenticate", "ticket": _ticket})
		_ticket = ""
	var latest: Array = []
	var combat := {}
	while socket.get_available_packet_count() > 0 and _deadline:
		var data = JSON.parse_string(socket.get_packet().get_string_from_utf8())
		if not data is Dictionary:
			_fail()
			return
		match data.get("type"):
			"authenticated":
				character = {}
				for owned in data.characters:
					if owned.id == character_id:
						character = owned
						break
				if character.is_empty():
					_fail()
					return
				_deadline = Time.get_ticks_msec() + TIMEOUT_MS
				_send({"type": "enter_world", "characterId": character_id})
			"entered_world":
				if data.characterId != character_id or data.worldId != "solmar":
					_fail()
					return
				connected = true
				_deadline = Time.get_ticks_msec() + SNAPSHOT_TIMEOUT_MS
				players_changed.emit(data.players)
				entered.emit()
			"snapshot":
				if connected:
					_deadline = Time.get_ticks_msec() + SNAPSHOT_TIMEOUT_MS
					latest = data.players
					combat = data.get("combat",{})
			"error":
				_fail()
	if connected and not latest.is_empty():
		players_changed.emit(latest)
		if not combat.is_empty():
			combat_changed.emit(combat)

func action(payload: Dictionary) -> void:
	if connected:
		_send(payload)

func move(direction: Vector2) -> void:
	if not connected or direction.is_equal_approx(_last):
		return
	var now := Time.get_ticks_msec()
	if direction != Vector2.ZERO and now - _last_send < 50:
		return
	_last = direction
	_last_send = now
	_send({"type": "move", "dx": direction.x, "dy": direction.y})

func _send(payload: Dictionary) -> void:
	if socket.send_text(JSON.stringify(payload)) != OK:
		_fail()

func _fail() -> void:
	_ticket = ""
	_deadline = 0
	connected = false
	socket.close()
	failed.emit()

func _exit_tree() -> void:
	if connected:
		socket.send_text('{"type":"leave_world"}')
	socket.close()
