extends Node3D

const Traveler = preload("res://traveler.gd")
const Chart = preload("res://chart.gd")
const Atlas = preload("res://atlas/atlas.gd")
@onready var camera: Camera3D = $Camera
@onready var realm = $Realm
@onready var city = $Solmar
var actors := {}
var chart := Chart.new()
var atlas := Atlas.new()
var yaw := 0.0
var pitch := .075
var zoom := 12.0
var touch_move := -1
var touch_look := -1
var dragging := false
var focused := true
var web_callback
var map_callback
var command_callback
var encounter := preload("res://encounter.gd").new()
var menu_open := false
var sensitivity := 1.
var invert := false
var preview := false

func _ready() -> void:
	add_child(atlas)
	add_child(encounter)
	encounter.setup(camera)
	realm.combat_changed.connect(func(data): encounter.sync(data,atlas))
	atlas.setup(city,$Sun)
	add_child(chart)
	chart.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	chart.mouse_filter = Control.MOUSE_FILTER_IGNORE
	chart.atlas = atlas
	chart.travelers = actors
	realm.players_changed.connect(_players)
	realm.failed.connect(_failed)
	realm.entered.connect(_entered)
	if OS.has_feature("web"):
		# Don't submit a full frame of the city behind the login overlay.
		city.hide()
		atlas.hide()
		chart.hide()
		var window = JavaScriptBridge.get_interface("window")
		city.reduced_motion = window.matchMedia("(prefers-reduced-motion: reduce)").matches
		web_callback = JavaScriptBridge.create_callback(_credentials)
		map_callback = JavaScriptBridge.create_callback(_map_button)
		window.tophToggleMap = map_callback
		command_callback = JavaScriptBridge.create_callback(_command)
		window.tophCommand = command_callback
		window.tophJoin(web_callback)
	elif OS.has_feature("editor"):
		# Local art review only. Web releases always require a ticket.
		preview = true
		realm.character_id = "local"
		_players([{"characterId":"local","x":0,"y":0,"archetype":"archer"}])
		_entered()

func _credentials(args: Array) -> void:
	realm.join(args[0], args[1], args[2])

func _command(args: Array) -> void:
	match args[0]:
		"menu","resume":
			menu_open = args[0]=="menu"
			dragging = false
			chart.touch = false
			touch_move = -1
			touch_look = -1
			realm.move(Vector2.ZERO)
		"settings":
			var options: Dictionary = JSON.parse_string(args[1])
			get_viewport().scaling_3d_scale = clampf(options.resolution/100.,.5,1.)
			$Sun.shadow_enabled = options.graphics != "low"
			$Sun.directional_shadow_max_distance = 57. if options.graphics=="high" else 26.
			AudioServer.set_bus_volume_db(0,linear_to_db(maxf(.0001,options.volume/100.)))
			AudioServer.set_bus_mute(0,options.volume==0)
			sensitivity = clampf(options.sensitivity/100.,.25,2.)
			invert = options.invert
			chart.minimap = options.map
		"camera":
			if realm.character.get("archetype")=="soldier":
				chart.aiming = not chart.aiming
				encounter.first_gun.visible = chart.aiming
				pitch = .08
		"attack","skill","drink","collect":
			if actors.has(realm.character_id) and not menu_open and not chart.expanded:
				encounter.perform(args[0],actors[realm.character_id],camera,realm)

func _map_button(_args: Array) -> void:
	if chart.visible:
		chart.expanded = not chart.expanded
		JavaScriptBridge.get_interface("window").tophMap(chart.expanded)

func _entered() -> void:
	chart.local_id = realm.character_id
	city.show()
	atlas.show()
	chart.show()
	_process(0.0)
	if OS.has_feature("web"):
		var hero: Dictionary = realm.character
		JavaScriptBridge.get_interface("window").tophStatus("ready",hero.name,hero.archetype,
			hero.level,hero.get("hpPercent"),hero.get("manaPercent"))

func _failed() -> void:
	city.hide()
	atlas.hide()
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
	yaw -= offset.x * .004 * sensitivity
	pitch = clampf(pitch + offset.y * .003 * sensitivity * (-1. if invert else 1.), -.95 if chart.aiming else -.29, 1.15)

func _input(event: InputEvent) -> void:
	if menu_open:
		return
	if chart.visible and chart.toggle(event):
		if OS.has_feature("web"):
			JavaScriptBridge.get_interface("window").tophMap(chart.expanded)
		return
	if event is InputEventMouseButton:
		if chart.aiming and event.button_index==MOUSE_BUTTON_LEFT and event.pressed:
			_command(["attack"])
			return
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
	if not focused or menu_open or chart.expanded:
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
	if focused and not menu_open:
		yaw += (int(Input.is_key_pressed(KEY_Q)) - int(Input.is_key_pressed(KEY_E))) * delta * 2
	var direction := _direction()
	if preview:
		hero.destination += Vector3(direction.x,0,direction.y)*6*delta
	else:
		realm.move(direction)
	for actor in actors.values():
		actor.position.y = 0
		actor.advance(delta)
	atlas.follow(Vector2(hero.position.x,hero.position.z))
	for actor in actors.values():
		actor.position.y = atlas.ground(Vector2(actor.position.x,actor.position.z))
	# Aim below the horizon while keeping the avatar in the lower third.
	var target := hero.position + Vector3.UP * 1.45
	encounter.animate(delta,hero)
	chart.yaw = yaw
	chart.queue_redraw()
	if chart.aiming:
		camera.position = target
		camera.rotation = Vector3(-pitch,yaw,0)
		hero.visible = false
		return
	var lift := .19 * smoothstep(2.6, 10.0, zoom)
	var orbit := pitch + lift
	var offset := Vector3(0,sin(orbit),cos(orbit)).rotated(Vector3.UP,yaw)
	var query := PhysicsRayQueryParameters3D.create(target, target + offset*zoom)
	var hit := get_world_3d().direct_space_state.intersect_ray(query)
	var distance := zoom if hit.is_empty() else maxf(.22, target.distance_to(hit.position)-.32)
	# Terrain is displaced by the district shader, outside the physics ray.
	if not atlas.current.is_empty() and atlas.current.id != "solmar":
		var district = atlas.active[atlas.current.id]
		for step in range(1,ceili(distance*2.)+1):
			var probe := target+offset*(step*.5)
			var local_point: Vector2 = Vector2(probe.x,probe.z)-atlas.current.center
			if probe.y < district.height_at(local_point)+.27:
				distance = maxf(.22,float(step-1)*.5)
				break
	elif offset.y < 0.:
		distance = minf(distance,1.16/-offset.y)
	camera.position = target + offset * distance
	camera.rotation = Vector3(-orbit + lift * smoothstep(1.0, 4.0, distance), yaw, 0)
	hero.visible = distance > .94
