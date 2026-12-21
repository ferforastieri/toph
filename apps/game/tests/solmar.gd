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
