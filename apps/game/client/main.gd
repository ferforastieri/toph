extends Node3D

const Traveler = preload("res://traveler.gd")
const Chart = preload("res://chart.gd")
@onready var camera: Camera3D = $Camera
@onready var realm = $Realm
@onready var city = $Solmar
var actors := {}
var chart := Chart.new()
var yaw := 0.0
var pitch := .075
var zoom := 12.0
var touch_move := -1
var touch_look := -1
var dragging := false
var focused := true
var web_callback
var preview := false

func _ready() -> void:
	add_child(chart)
	chart.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	chart.mouse_filter = Control.MOUSE_FILTER_IGNORE
	chart.streets = city.landmarks
	chart.bounds = city.bounds
	chart.fountain = city.fountain
	chart.travelers = actors
	realm.players_changed.connect(_players)
	realm.failed.connect(_failed)
	realm.entered.connect(_entered)
	if OS.has_feature("web"):
		# Don't submit a full frame of the city behind the login overlay.
		city.hide()
		chart.hide()
		var window = JavaScriptBridge.get_interface("window")
		city.reduced_motion = window.matchMedia("(prefers-reduced-motion: reduce)").matches
		web_callback = JavaScriptBridge.create_callback(_credentials)
		window.tophJoin(web_callback)
	elif OS.has_feature("editor"):
		# Local art review only. Web releases always require a ticket.
		preview = true
		realm.character_id = "local"
		_players([{"characterId":"local","x":0,"y":0,"archetype":"archer"}])
		_entered()

func _credentials(args: Array) -> void:
	realm.join(args[0], args[1], args[2])

func _entered() -> void:
	chart.local_id = realm.character_id
	city.show()
	chart.show()
	_process(0.0)
	if OS.has_feature("web"):
		JavaScriptBridge.get_interface("window").tophStatus("ready")

func _failed() -> void:
	city.hide()
	chart.hide()
	if OS.has_feature("web"):
		JavaScriptBridge.get_interface("window").tophStatus("error")

func _players(players: Array) -> void:
	var visible_ids := {}
	for player in players:
		var id: String = player.characterId
		visible_ids[id] = true
		if not actors.has(id):
			var actor := Traveler.new()
			actors[id] = actor
			add_child(actor)
			actor.spawn(player, id == realm.character_id)
		else:
			actors[id].target(player)
	for id in actors.keys():
		if not visible_ids.has(id):
			actors[id].queue_free()
			actors.erase(id)

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		focused = false
		if is_node_ready():
			realm.move(Vector2.ZERO)
			touch_move = -1
			touch_look = -1
			chart.touch = false
			dragging = false
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN:
		focused = true

func _look(offset: Vector2) -> void:
	yaw -= offset.x * .004
	pitch = clampf(pitch + offset.y * .003, -.07, 1.15)

func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		if event.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]:
			dragging = event.pressed
		elif event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
			zoom = clampf(zoom * (0.88 if event.button_index == MOUSE_BUTTON_WHEEL_UP else 1.0/0.88), 2.6, 25.0)
	elif event is InputEventMouseMotion and dragging:
		_look(event.relative)
	elif event is InputEventScreenTouch:
		if event.pressed:
			if event.position.x < chart.size.x * .45 and touch_move == -1:
				touch_move = event.index
				chart.stick = event.position
				chart.thumb = Vector2.ZERO
				chart.touch = true
			elif touch_look == -1:
				touch_look = event.index
		elif touch_move == event.index:
			touch_move = -1
			chart.touch = false
		elif touch_look == event.index:
			touch_look = -1
	elif event is InputEventScreenDrag:
		if event.index == touch_move:
			chart.thumb = ((event.position-chart.stick)/70).limit_length()
		elif event.index == touch_look:
			_look(event.relative)

func _direction() -> Vector2:
	if not focused:
		return Vector2.ZERO
	var direction := Vector2.ZERO
	if Input.is_key_pressed(KEY_W) or Input.is_key_pressed(KEY_UP):
		direction.y -= 1
	if Input.is_key_pressed(KEY_S) or Input.is_key_pressed(KEY_DOWN):
		direction.y += 1
	if Input.is_key_pressed(KEY_A) or Input.is_key_pressed(KEY_LEFT):
		direction.x -= 1
	if Input.is_key_pressed(KEY_D) or Input.is_key_pressed(KEY_RIGHT):
		direction.x += 1
	if chart.touch:
		direction = chart.thumb
	return direction.limit_length().rotated(-yaw)

func _process(delta: float) -> void:
	if not actors.has(realm.character_id):
		return
	var hero: Traveler = actors[realm.character_id]
	if focused:
		yaw += (int(Input.is_key_pressed(KEY_Q)) - int(Input.is_key_pressed(KEY_E))) * delta * 2
	var direction := _direction()
	if preview:
		hero.destination += Vector3(direction.x,0,direction.y)*6*delta
	else:
		realm.move(direction)
	for actor in actors.values():
		actor.advance(delta)
	# Aim below the horizon while keeping the avatar in the lower third.
	var target := hero.position + Vector3.UP * 1.45
	var lift := .19 * smoothstep(2.6, 10.0, zoom)
	var orbit := pitch + lift
	var offset := Vector3(0,sin(orbit),cos(orbit)).rotated(Vector3.UP,yaw)
	var query := PhysicsRayQueryParameters3D.create(target, target + offset*zoom)
	var hit := get_world_3d().direct_space_state.intersect_ray(query)
	var distance := zoom if hit.is_empty() else maxf(.22, target.distance_to(hit.position)-.32)
	camera.position = target + offset * distance
	camera.rotation = Vector3(-orbit + lift * smoothstep(1.0, 4.0, distance), yaw, 0)
	hero.visible = distance > .94
	chart.yaw = yaw
	chart.queue_redraw()
