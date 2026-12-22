extends Node3D

const Equipment = preload("res://equipment.gd")
const Beast = preload("res://beast.gd")
var markers := {}
var mobs := {}
var loot := {}
var last_ui := ""
var sound := AudioStreamPlayer.new()
var first_gun := Equipment.new()
var recoil := 0.
var last_feedback := 0
var camera_view: Camera3D

func setup(camera: Camera3D) -> void:
	camera_view = camera
	add_child(sound)
	camera.add_child(first_gun)
	first_gun.equip("rifle")
	first_gun.scale = Vector3.ONE*.42
	first_gun.position = Vector3(.16,-.16,-.26)
	first_gun.rotation.y = .12
	first_gun.hide()

func _tone(hz: float) -> void:
	var clip := AudioStreamWAV.new()
	clip.format = AudioStreamWAV.FORMAT_8_BITS
	clip.mix_rate = 22050
	var samples := PackedByteArray()
	for i in 3600:
		var t := i/22050.
		samples.append(int(80*sin(TAU*hz*t*(1.-t*1.3))*exp(-t*24)) & 255)
	clip.data = samples
	sound.stream = clip
	sound.play()

func marker(drop: bool, slot: int) -> Node3D:
	var unit := Equipment.new()
	add_child(unit)
	var label := Label3D.new()
	label.name = "Caption"
	label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	label.font_size = 48
	label.outline_size = 12
	label.position.y = 1.02 if drop else Beast.HEIGHTS[slot]
	label.modulate = Color("ffdc88") if drop else Color("ffb2a1")
	unit.add_child(label)
	if drop:
		unit.tint = Color("2aedb9")
		unit.gem(Vector3(0,.39,0),.23)
		var ring := TorusMesh.new()
		ring.inner_radius = .42
		ring.outer_radius = .48
		Equipment.part(unit,ring,Vector3(0,.06,0),Equipment.GOLD,true)
	else:
		var beast := Beast.new()
		beast.name = "Beast"
		unit.add_child(beast)
		beast.setup(slot)
	return unit

func sync(data: Dictionary, atlas: Node3D) -> void:
	var active := {}
	mobs.clear()
	loot.clear()
	for drop in [false,true]:
		for info in (data.drops if drop else data.mobs):
			var id = info.id
			active[id] = true
			if not markers.has(id):
				markers[id] = marker(drop,0 if drop else posmod(int(id)-1,Beast.FORMS.size()))
			var node: Node3D = markers[id]
			node.position = Vector3(info.x,atlas.ground(Vector2(info.x,info.y)),info.y)
			if drop:
				loot[id] = node
				node.get_node("Caption").text = "x%d   +%d XP" % [info.crystals,info.xp]
				if info.potions and not node.has_node("Potion"):
					var bottle := SphereMesh.new()
					bottle.radius = .14
					bottle.height = .34
					Equipment.part(node,bottle,Vector3(.31,.22,0),Color("d82145"),true).name = "Potion"
					var cork := CylinderMesh.new()
					cork.top_radius = .075
					cork.bottom_radius = .06
					cork.height = .10
					Equipment.part(node,cork,Vector3(.31,.41,0),Equipment.GOLD)
			else:
				mobs[id] = node
				if info.hp < node.get_meta("hp",info.hp):
					node.set_meta("hit",1.)
				if info.strikeTick != node.get_meta("strike",info.strikeTick):
					node.set_meta("lunge",1.)
				node.set_meta("strike",info.strikeTick)
				node.set_meta("hp",info.hp)
				node.get_node("Caption").text = "%d / %d" % [info.hp,info.maxHp]
	for id in markers.keys():
		if not active.has(id):
			markers[id].queue_free()
			markers.erase(id)
	if last_feedback != int(data.feedbackTick):
		last_feedback = int(data.feedbackTick)
		_tone(890. if data.feedback.ends_with("XP") else 160.)
	if OS.has_feature("web"):
		var json := JSON.stringify(data)
		if json != last_ui:
			last_ui = json
			JavaScriptBridge.get_interface("window").tophCombat(json)

func perform(action: String, hero: Node3D, camera: Camera3D, realm: Node) -> void:
	if action == "drink":
		realm.action({"type":"drink"})
		return
	var collecting := action == "collect"
	var targets := loot if collecting else mobs
	var best := INF
	var chosen = null
	for id in targets:
		var pos: Vector3 = targets[id].position
		var score := hero.position.distance_to(pos)
		if not collecting:
			var dir := camera.global_position.direction_to(pos+Vector3.UP)
			var aim := -camera.global_basis.z.dot(dir)
			if first_gun.visible:
				if aim < .994:
					continue
				score = 1.-aim
			elif aim < .45:
				continue
			else:
				score += (1.-aim)*20.
		if score < best:
			best = score
			chosen = id
	if chosen == null:
		return
	if collecting:
		realm.action({"type":"collect","dropId":chosen})
	else:
		var delta_pos: Vector3 = targets[chosen].position-hero.position
		hero.model.rotation.y = atan2(delta_pos.x,delta_pos.z)
		realm.action({"type":"attack","target":int(chosen),"skill":action=="skill"})

func animate(delta: float, hero: Node3D) -> void:
	var t := Time.get_ticks_msec()*.001
	recoil = hero.swing
	first_gun.position.z = -.26+recoil*.045
	for node in markers.values():
		var caption: Label3D = node.get_node("Caption")
		var distance := camera_view.global_position.distance_to(caption.global_position)
		var depth := -camera_view.to_local(caption.global_position).z
		caption.visible = depth > .72 and depth > distance*.66
		caption.pixel_size = clampf(.00042*depth,.0005,.012)
	for node in mobs.values():
		var diff: Vector3 = hero.position-node.position
		node.rotation.y = atan2(diff.x,diff.z)
		var lunge := move_toward(node.get_meta("lunge",0.),0.,delta*2.5)
		var hit := move_toward(node.get_meta("hit",0.),0.,delta*4.)
		node.set_meta("hit",hit)
		node.set_meta("lunge",lunge)
		node.get_node("Beast").pose(t,lunge,hit)
	for node in loot.values():
		node.rotation.y += delta
