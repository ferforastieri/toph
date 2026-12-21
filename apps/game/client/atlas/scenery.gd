extends Node3D

const COMMON = ["limoeiro","flamboia","barco","ilha","serra","lampiao","farol","barril",
	"caixote","lanterna","fruta","feira","torre","encosta","sol"]
var finishes := {}

func place(model: String, at: Vector3, yaw := 0., factor := 1.) -> Node3D:
	var folder := "solmar" if model in COMMON else "atlas"
	var item: Node3D = load("res://%s/%s.glb" % [folder,model]).instantiate()
	item.position = at
	item.rotation.y = yaw
	item.scale = Vector3.ONE * factor
	add_child(item)
	if model in ["vulcao","penhasco","cascata","serra"]:
		if not finishes.has(model):
			var stone := ShaderMaterial.new()
			stone.shader = preload("res://atlas/rock.gdshader")
			stone.set_shader_parameter("rock",preload("res://solmar/materiais/cliff.jpg"))
			stone.set_shader_parameter("volcanic",model == "vulcao")
			stone.set_shader_parameter("alpine",model == "serra")
			finishes[model] = stone
		for part: MeshInstance3D in item.find_children("*","MeshInstance3D",true,false):
			for i in part.mesh.get_surface_count():
				if part.mesh.surface_get_material(i).resource_name == "cliff":
					part.set_surface_override_material(i,finishes[model])
	var family := model.get_slice("_",0)
	if model in ["hangar","antena"]:
		family = "astralis"
	if model == "fundicao":
		family = "ignis"
	if model in ["anemona","arco_perola","gruta"]:
		family = "marea"
	if family in ["astralis","ignis","marea","cristais","serena"]:
		_glass(item,family,model in ["arco_perola","anemona"])
	if model in ["capim","canteiro","trigo","caixote","barril","lanterna","lampiao"]:
		for mesh in item.find_children("*","MeshInstance3D",true,false):
			mesh.visibility_range_end = 65. if model != "lampiao" else 130.
			mesh.visibility_range_end_margin = 4.
	return item

func _glass(item: Node3D, family: String, nacre: bool) -> void:
	var tone := Color({"astralis":"30eac6","marea":"76ffff","ignis":"ff4714",
		"serena":"ff5119","cristais":"55d5ed"}[family])
	for part: MeshInstance3D in item.find_children("*","MeshInstance3D",true,false):
		for i in part.mesh.get_surface_count():
			var original: Material = part.mesh.surface_get_material(i)
			if original.resource_name not in ["light","glass"]:
				continue
			if nacre and original.resource_name == "glass":
				if not finishes.has("pearl"):
					var pearl := ShaderMaterial.new()
					pearl.shader = preload("res://atlas/pearl.gdshader")
					finishes.pearl = pearl
				part.set_surface_override_material(i,finishes.pearl)
				continue
			var key := family+original.resource_name
			if not finishes.has(key):
				var glass: StandardMaterial3D = original.duplicate()
				glass.emission_enabled = true
				glass.emission = tone
				glass.emission_energy_multiplier = .76 if original.resource_name == "light" else .23
				finishes[key] = glass
			part.set_surface_override_material(i,finishes[key])

func surface(shape: Mesh, at: Vector3, material: Material) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = shape
	node.material_override = material
	node.position = at
	add_child(node)
	return node

func paving(palette: Array, town: bool, timber := false) -> ShaderMaterial:
	var mat := ShaderMaterial.new()
	mat.shader = preload("res://atlas/ground.gdshader")
	mat.set_shader_parameter("stone",preload("res://solmar/paving.jpg"))
	mat.set_shader_parameter("relief",preload("res://solmar/normal.jpg"))
	mat.set_shader_parameter("soil",preload("res://solmar/materiais/cliff.jpg"))
	mat.set_shader_parameter("grain",preload("res://solmar/materiais/oak.jpg"))
	mat.set_shader_parameter("town",town)
	mat.set_shader_parameter("timber",timber)
	mat.set_shader_parameter("tint",Color(palette[0]))
	mat.set_shader_parameter("grass",Color(palette[1]))
	mat.set_shader_parameter("rural",palette[5])
	return mat

func wood() -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.albedo_texture = preload("res://solmar/materiais/oak.jpg")
	material.uv1_triplanar = true
	material.albedo_color = Color("a57045")
	return material

func beam(a: Vector3, b: Vector3, width: float, height: float, mat: Material) -> void:
	var mesh := BoxMesh.new()
	mesh.size = Vector3(width,height,a.distance_to(b))
	var piece := surface(mesh,(a+b)/2,mat)
	piece.look_at(to_global(b),Vector3.UP if a.x != b.x or a.z != b.z else Vector3.RIGHT)

func flat(p: Vector2, y := 0.) -> Vector3:
	return Vector3(p.x,y,p.y)
