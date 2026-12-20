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
	quit()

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
