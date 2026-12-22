extends SceneTree

const HOUSE = preload("res://solmar/casa.tscn")

func _initialize() -> void:
	_check.call_deferred()

func _check() -> void:
	var scene = preload("res://main.tscn").instantiate()
	root.add_child(scene)
	await process_frame
	if not scene.actors.has("local") or not scene.city.bounds.has_point(Vector2.ZERO):
		push_error("Solmar: spawn inválido")
		quit(1)
		return
	if not _combat(scene):
		push_error("Combate: equipamento, animação, criatura, coleta ou câmera inválida")
		quit(1)
		return
	print("Combate: nove classes, animações, câmera, criaturas e coleta verificadas.")
	for facade in ["mare", "coral", "noite", "mel"]:
		var house = HOUSE.instantiate()
		house.fachada = facade
		root.add_child(house)
		for roof in ["jade", "cobre", "anil", "mel"]:
			house.telhado = roof
			for canopy in ["jade", "cobre", "sem"]:
				house.toldo = canopy
				for balcony in [false,true]:
					house.sacada = balcony
					for right in [false, true]:
						house.chamine_direita = right
						if not _valid(house):
							push_error("Solmar: montagem incorreta em %s/%s/%s" % [facade,roof,canopy])
							quit(1)
							return
		house.queue_free()
		await process_frame
	print("Solmar: entrada local e 192 combinações de fachada verificadas.")
	if not await _atlas(scene):
		push_error("Atlas: região, planta ou trecho de estrada inválido")
		quit(1)
		return
	print("Atlas: 15 regiões, 21 estradas, entradas e retorno à cidade verificados.")
	quit()

func _combat(scene: Node3D) -> bool:
	var skins = preload("res://equipment.gd").SKINS
	if skins.size() != 9:
		return false
	for id in skins:
		var actor := preload("res://traveler.gd").new()
		scene.add_child(actor)
		actor.spawn({"archetype":id,"x":0,"y":0},true)
		var pieces := ["head_"+id, "collar_"+id, "belt_"+id, "boot_right", "boot_left", "glove_left", "glove_right", "weapon_"+skins[id][2]]
		if id=="warrior":
			pieces = ["Portrait","Harness","weapon_sword"]
			if not actor.weapon.has_node("weapon_sword"):
				return false
		for piece in pieces:
			var mesh = actor.model.find_child(piece,true,false)
			if not mesh is MeshInstance3D or not mesh.mesh:
				return false
			if id=="warrior" and not mesh.material_override is ShaderMaterial:
				return false
		if actor.rifle != (id == "soldier"):
			return false
		if id=="warrior" and not _warrior(actor):
			return false
		# Sample both hands at rest, through a strike and into the run cycle.
		for frame in 50:
			if frame == 12:
				actor.target({"x":0,"y":0,"actionTick":1})
			if frame >= 25:
				actor.destination = actor.position + Vector3.FORWARD
			actor.advance(1./30.)
			var grip := actor.skeleton.get_bone_global_pose(actor.grip).origin
			if actor.weapon.position.distance_to(grip) > .001:
				return false
			if id=="warrior":
				# The blade runs along local Y. A roll changes Euler X during the thrust.
				var forward := actor.weapon.basis.y.z
				if frame == 14 and forward >= 0.:
					return false
				if frame == 19 and forward < .9:
					return false
			elif frame == 16 and actor.weapon.rotation.x <= 0:
				return false
			if actor.rifle:
				var left := actor.skeleton.find_bone("Fist1.L")
				var support := actor.weapon.position + actor.weapon.basis*Vector3(0,-.052,-.35)
				if actor.skeleton.get_bone_global_pose(left).origin.distance_to(support) > .01:
					return false
		if actor.animation.current_animation != "Run" or actor.swing != 0.:
			return false
		actor.free()
	scene.realm.character = {"archetype":"archer"}
	scene._command(["camera"])
	if scene.chart.aiming:
		return false
	scene.realm.character = {"archetype":"soldier"}
	scene._command(["camera"])
	scene._process(.02)
	if scene.actors.local.visible or not scene.encounter.first_gun.visible:
		return false
	scene._command(["camera"])
	var view := {"mobs":[],"drops":[],"feedbackTick":0}
	for id in range(1,5):
		view.mobs.append({"id":id,"x":0,"y":-5-id,"hp":100,"maxHp":100,"strikeTick":0})
	scene.encounter.sync(view,scene.atlas)
	for id in range(1,5):
		var beast = scene.encounter.mobs[id].get_node("Beast")
		if beast.form != ["wolf","bird","boar","drake"][id-1]:
			return false
		if id==1:
			if not _wolf(beast):
				return false
			continue
		if not beast.head.mesh or not beast.tail.mesh or not beast.get_node("body").mesh:
			return false
		beast.pose(0.,.5,0.)
		if id%2:
			if beast.legs.size()!=4 or not beast.jaw.mesh or beast.jaw.rotation.x<.3:
				return false
		elif beast.wings.size()!=2 or not is_equal_approx(beast.wings[0].rotation.z,-beast.wings[1].rotation.z):
			return false
	view.mobs[0].hp = 50
	view.mobs[0].strikeTick = 1
	scene.encounter.sync(view,scene.atlas)
	scene._process(.05)
	if scene.encounter.mobs[1].get_meta("hit") <= 0 or not scene.actors.local.visible:
		return false
	view.mobs.clear()
	view.drops.append({"id":"test","x":0,"y":-6,"xp":25,"crystals":1,"potions":1})
	scene.encounter.sync(view,scene.atlas)
	if not scene.encounter.mobs.is_empty() or not scene.encounter.loot.has("test"):
		return false
	view.drops.clear()
	scene.encounter.sync(view,scene.atlas)
	return scene.encounter.markers.is_empty()

func _warrior(actor: Node3D) -> bool:
	var face := actor.model.find_child("Portrait",true,false) as MeshInstance3D
	if (face.mesh.surface_get_format(0) & Mesh.ARRAY_FORMAT_TEX_UV) == 0:
		return false
	var sword := actor.weapon.get_node("weapon_sword") as MeshInstance3D
	if (sword.mesh.surface_get_format(0) & Mesh.ARRAY_FORMAT_COLOR) == 0:
		return false
	var rig: Skeleton3D = actor.skeleton
	var foot := rig.find_bone("Foot.R")
	var idle := rig.get_bone_global_pose(foot)
	for phase in [.76,.46,.21,0.]:
		actor.swing = phase
		actor.advance(0.)
		var sole := rig.get_bone_global_pose(foot)
		if phase==.46 and sole.origin.z-idle.origin.z<.29:
			return false
		if not is_equal_approx(sole.origin.y,idle.origin.y):
			return false
		if actor.weapon.position.distance_to(rig.get_bone_global_pose(actor.grip).origin)>.001:
			return false
	return rig.get_bone_global_pose(foot).is_equal_approx(idle)

func _wolf(beast: Node3D) -> bool:
	var rig: Skeleton3D = beast.wolf.rig
	for part in ["Pelt","Ruff","Mask","Fangs","Paws","Ears"]:
		var mesh := beast.find_child(part,true,false) as MeshInstance3D
		if not mesh or not mesh.skin or not mesh.material_override:
			return false
		if part not in ["Mask","Ruff"] and (mesh.mesh.surface_get_format(0) & Mesh.ARRAY_FORMAT_TEX_UV2) == 0:
			return false
	var joints := ["front paw.L","front paw.R","back paw.L","back paw.R","Jaw","Head","Tail Base"]
	var rest := {}
	for joint in joints:
		var idx := rig.find_bone(joint)
		if idx<0:
			return false
		rest[idx] = rig.get_bone_global_pose(idx)
	beast.pose(0.,.5,0.)
	for idx in rest:
		if rig.get_bone_global_pose(idx).is_equal_approx(rest[idx]):
			return false
	beast.pose(0.,0.,0.)
	for idx in rest:
		if not rig.get_bone_global_pose(idx).is_equal_approx(rest[idx]):
			return false
	return beast.wolf.position.is_zero_approx()

func _atlas(scene: Node3D) -> bool:
	var atlas = scene.atlas
	var actor = scene.actors.local
	if atlas.towns.size() != 15 or atlas.roads.size() != 21:
		return false
	var key := InputEventKey.new()
	key.keycode = KEY_M
	key.pressed = true
	scene._input(key)
	if not scene.chart.expanded:
		return false
	key.keycode = KEY_ESCAPE
	scene._input(key)
	if scene.chart.expanded:
		return false
	for town in atlas.towns.values():
		actor.position = Vector3(town.center.x,0,town.center.y)
		actor.destination = actor.position
		scene._process(.0)
		if atlas.current.get("id") != town.id or town.exits.is_empty():
			return false
		if not town.chart is Texture2D or town.chart.get_size() != town.bounds.size*2:
			return false
		if town.id != "solmar":
			if not atlas.active.has(town.id):
				return false
			var district = atlas.active[town.id]
			if district.field.get_size() != Vector2i(town.bounds.size*2):
				return false
			for gate in town.exits:
				if absf(district.height_at(gate.point-town.center)) > .01:
					return false
			if town.id == "serena" and (actor.position.y < 5.9 or atlas.ground(town.center+Vector2(0,-54)) < 20.):
				return false
		await process_frame
	for road in atlas.roads:
		var points: PackedVector2Array = road.points
		if road.length < 2000 or points.size() != 41:
			return false
		if not road.a.bounds.grow(.01).has_point(points[0]) or not road.b.bounds.grow(.01).has_point(points[-1]):
			return false
		var mid := points[20]
		actor.position = Vector3(mid.x,0,mid.y)
		actor.destination = actor.position
		scene._process(.0)
		if not atlas.current.is_empty() or atlas.trail.route != road or atlas.active.size() > 18:
			return false
		await process_frame
	actor.position = Vector3.ZERO
	actor.destination = actor.position
	scene._process(.0)
	return scene.city.visible and atlas.current.id == "solmar" and not atlas.active.has("kharun")

func _valid(house: Node3D) -> bool:
	var expected := 5 + int(house.sacada) + (0 if house.toldo == "sem" else 2)
	if house.get_child_count() != expected:
		return false
	for part in house.get_children():
		if part.find_children("*", "MeshInstance3D", true, false).is_empty():
			return false
	var near_mesh: MeshInstance3D = house.get_child(0).find_children("*", "MeshInstance3D", true, false)[0]
	var far_mesh: MeshInstance3D = house.get_child(1).find_children("*", "MeshInstance3D", true, false)[0]
	var chimney := house.get_child(3) as Node3D
	return near_mesh.get_node_or_null(near_mesh.visibility_parent) == far_mesh \
		and far_mesh.visibility_range_begin > 0 \
		and chimney.position.x == (2.0 if house.chamine_direita else -2.0)
