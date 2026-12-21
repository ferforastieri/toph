extends Node3D

const MATERIAL = preload("res://solmar/paving.gdshader")
const WATER = preload("res://solmar/water.gdshader")
const LAYOUT = "res://solmar/layout.txt"
const HOUSE = preload("res://solmar/casa.tscn")
const ARCH = preload("res://solmar/arcada.tscn")
const ROOFS = {"mare": "jade", "coral": "cobre", "noite": "anil", "mel": "mel"}
var landmarks: Array[Dictionary] = []
var bounds: Rect2
var fountain: Vector2
var boats: Array[Node3D] = []
var elapsed := 0.0
var reduced_motion := false
var env := Environment.new()

func _ready() -> void:
	var sky := Sky.new()
	env.background_mode = Environment.BG_SKY
	env.sky = sky
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("accbf1")
	env.ambient_light_energy = 0.53
	env.fog_enabled = true
	env.fog_density = 0.00215
	env.fog_light_color = Color("abc1d6")
	env.fog_sky_affect = 0.08
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.tonemap_exposure = .89
	var atmosphere := WorldEnvironment.new()
	atmosphere.environment = env
	add_child(atmosphere)
	var layout := FileAccess.open(LAYOUT, FileAccess.READ)
	while layout.get_position() < layout.get_length():
		var row := layout.get_line().split(" ", false)
		if row.is_empty() or row[0].begins_with("#"):
			continue
		var at := Vector3(float(row[1]), 0, float(row[2]))
		var size := Vector2(float(row[4]), float(row[5]))
		if row[0] == "quay":
			bounds = Rect2(Vector2(at.x, at.z) - size, size * 2.0)
			continue
		var piece := _place(row[0], at, float(row[3]))
		landmarks.append({"point": Vector2(at.x, at.z), "size": size})
		_collision(at, size, float(row[6]))
		if row[0] == "sol":
			fountain = Vector2(at.x, at.z)
			_fountain(at)
			_lantern(at + Vector3.UP * 4.1, 4.8, 1.4)
		elif row[0] in ["fruta", "feira"]:
			_stall(piece)
		elif row[0] in ["limoeiro", "flamboia"]:
			for i in 6:
				var a := TAU * i / 6
				var point := at + Vector3(cos(a),.26,sin(a)) * .86
				_place("arbusto", point, 60 * i).scale = Vector3.ONE * (1.4 + .17 * (i % 3))
		elif row[0] == "lampiao":
			_lantern(at + Vector3.UP * 3.5, 5.5, .97)
		elif row[0] in ["barril", "caixote"]:
			var accessory := "lanterna" if row[0] == "barril" else "cesto"
			var height := .89 if row[0] == "barril" else .35
			_place(accessory, at + Vector3.UP * height, float(row[3])).scale = Vector3.ONE * (1.0 if accessory == "lanterna" else 1.7)
	var center := bounds.get_center()
	_quay(Vector3(center.x,0,center.y),bounds.size)
	_flags(Vector2(-18, 14), Vector2(20, 14), 8.35)
	_flags(Vector2(-37, 0), Vector2(-18, -5), 6.05)
	_flags(Vector2(18, -5), Vector2(38, 0), 6.05)
	for x in [-20,0,20]:
		var arch := ARCH.instantiate()
		arch.position = Vector3(x,0,-43)
		add_child(arch)
	_horizon()

func _flags(left: Vector2, right: Vector2, height: float) -> void:
	# The rope spans local X = -1..1; anchor it to the two gable walls.
	var center := (left + right) * .5
	var anchors := (right - left).abs() - Vector2(7, 0)
	var cord := _place("festa", Vector3(center.x, height, center.y))
	cord.rotation.y = -atan2(right.y - left.y, anchors.x)
	cord.scale.x = anchors.length() * .5

func _horizon() -> void:
	_place("cupula", Vector3(0,0,-227))
	for i in range(-2,3):
		var at := Vector3(i*71,0,-162 + absi(i)*7)
		_place("encosta", at).scale.y = [1.1,1.46,.84,1.22,1.36][i+2]
		_place("ilha", at + Vector3(0,-1,7), i*7).scale = Vector3(3.5,.58,1.2)
	for i in 14:
		var a := TAU * i / 14
		var radial := Vector3(sin(a),0,cos(a))
		if radial.z >= 0 and absf(radial.x) < .35 or absf(radial.z) < .35:
			continue
		var ridge := _place("serra", radial * (305 + i%3*32),rad_to_deg(a))
		ridge.scale = Vector3(1.25,.75 + .16 * (i%4),1.4)
		if radial.z > -.55:
			var isle := _place("ilha", radial * (178 + i%4*21), i*37)
			isle.scale = Vector3(3.1 + i%3*.55, .84 + .45 * (i % 4), 2.75)
	for i in 15:
		var a := TAU * i / 15 + .22
		if absf(cos(a)) < .12 or (cos(a) > 0 and absf(sin(a)) < .12):
			continue
		var ship := _place("barco", Vector3(sin(a), -1, cos(a)) * (114 + i%2*6), i * 57)
		boats.append(ship)

func _lantern(at: Vector3, radius: float, energy: float) -> void:
	var glow := OmniLight3D.new()
	glow.position = at
	glow.omni_range = radius
	glow.omni_attenuation = 1.7
	glow.light_color = Color("ffac56")
	glow.light_energy = energy
	add_child(glow)
	var flare := QuadMesh.new()
	flare.size = Vector2.ONE * (3.0 if energy > 1.3 else 1.7)
	var light_material := ShaderMaterial.new()
	light_material.shader = preload("res://solmar/glow.gdshader")
	_surface(flare, at, light_material)

func _stall(stall: Node3D) -> void:
	for side in [-1, 1]:
		_place("lanterna", stall.to_global(Vector3(1.55 * side,1.72,.78)), stall.rotation_degrees.y)
	_lantern(stall.to_global(Vector3(0,1.95,1.31)),3.3,1.1)

func _place(model: String, at: Vector3, yaw := 0.0) -> Node3D:
	var module: Node3D
	if ROOFS.has(model):
		var house = HOUSE.instantiate()
		house.fachada = model
		house.telhado = ROOFS[model]
		house.toldo = "jade" if model in ["mare", "noite"] else "cobre"
		house.sacada = model != "mel"
		house.chamine_direita = at.x > 0
		module = house
	else:
		module = load("res://solmar/%s.glb" % model).instantiate()
	module.position = at
	module.rotation_degrees.y = yaw
	add_child(module)
	if model in ["arbusto", "cesto", "lanterna", "caixote", "barril"]:
		for mesh in module.find_children("*","MeshInstance3D",true,false):
			mesh.visibility_range_end = 32.0
			mesh.visibility_range_end_margin = 3.0
	return module

func _collision(at: Vector3, size: Vector2, height: float) -> void:
	var body := StaticBody3D.new()
	var collider := CollisionShape3D.new()
	if size.y == 0.0:
		var cylinder := CylinderShape3D.new()
		cylinder.height = height
		cylinder.radius = size.x
		collider.shape = cylinder
	else:
		var box := BoxShape3D.new()
		box.size = Vector3(size.x * 2, height, size.y * 2)
		collider.shape = box
	add_child(body)
	body.add_child(collider)
	body.position = at + Vector3.UP * height / 2

func _surface(shape: PrimitiveMesh, at: Vector3, material: Material) -> void:
	var node := MeshInstance3D.new()
	node.mesh = shape
	node.material_override = material
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.position = at
	add_child(node)

func _water(scale_factor: float) -> ShaderMaterial:
	var mat := ShaderMaterial.new()
	mat.shader = WATER
	mat.set_shader_parameter("ripples", preload("res://solmar/waves.jpg"))
	mat.set_shader_parameter("scale", scale_factor)
	return mat

func _quay(at: Vector3, size: Vector2) -> void:
	var floor_mesh := PlaneMesh.new()
	floor_mesh.size = size
	var paving := ShaderMaterial.new()
	paving.shader = MATERIAL
	paving.set_shader_parameter("extent", size)
	paving.set_shader_parameter("origin", fountain - bounds.position)
	paving.set_shader_parameter("limestone", preload("res://solmar/paving.jpg"))
	paving.set_shader_parameter("relief", preload("res://solmar/normal.jpg"))
	paving.set_shader_parameter("patina", preload("res://solmar/patina.jpg"))
	_surface(floor_mesh, at, paving)
	var wall := StandardMaterial3D.new()
	wall.albedo_texture = preload("res://solmar/paving.jpg")
	wall.uv1_triplanar = true
	wall.uv1_scale = Vector3.ONE * 0.25
	for side in [-1, 1]:
		for axis in 2:
			var axis_x := axis == 0
			var width := size.x if axis_x else size.y
			var center: Vector3 = at + (Vector3.BACK * size.y if axis_x else Vector3.RIGHT * size.x) * side / 2
			var along := Vector3.RIGHT if axis_x else Vector3.BACK
			var opening := 0.0 if axis_x else -at.z
			var spans := [Vector2(-width/2,opening-6),Vector2(opening+6,width/2)]
			if axis_x and side == -1:
				spans = [Vector2(-width/2,width/2)]
			for span in spans:
				var edge := BoxMesh.new()
				var length: float = span.y-span.x
				edge.size = Vector3(length,2.6,.38) if axis_x else Vector3(.38,2.6,length)
				_surface(edge, center + along*(span.x+span.y)/2 + Vector3.DOWN*.76, wall)
			for j in 8:
				var point := center + (Vector3.RIGHT if axis_x else Vector3.BACK) * width * (j / 8.0 - .5)
				if axis_x and side == 1 and j == 4:
					continue
				_place("lampiao", point, 0 if axis_x else 90).scale = Vector3.ONE * .78

func _fountain(at: Vector3) -> void:
	var pool := CylinderMesh.new()
	pool.top_radius = 2.17
	pool.bottom_radius = 2.17
	pool.height = .035
	_surface(pool, at + Vector3.UP * .71, _water(5))
	var stream := ShaderMaterial.new()
	stream.shader = preload("res://solmar/jet.gdshader")
	stream.set_shader_parameter("waves", preload("res://solmar/waves.jpg"))
	var jets := SurfaceTool.new()
	jets.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in 12:
		var angle := i * TAU / 12
		for j in 24:
			var t := j / 23.0
			var axis := Vector3(1.19 + .86*t, 2.33 + .67*t - 2.32*t*t, 0)
			var radial := Vector3(4.64*t-.67,.86,0).normalized()
			for k in 9:
				var phase := TAU * k / 8
				var normal := radial * cos(phase) + Vector3.BACK * sin(phase)
				var p := axis + normal * (.046 + .019 * cos(PI*t))
				jets.set_uv(Vector2(phase / TAU,t))
				jets.set_normal(normal.rotated(Vector3.UP, angle))
				jets.add_vertex(p.rotated(Vector3.UP, angle))
				if j > 0 and k > 0:
					var index := (i * 24 + j) * 9 + k
					for offset in [10, 9, 1, 1, 9, 0]:
						jets.add_index(index - offset)
	var water := MeshInstance3D.new()
	water.mesh = jets.commit()
	water.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	water.material_override = stream
	water.position = at
	add_child(water)

func _process(delta: float) -> void:
	if reduced_motion:
		return
	elapsed += delta
	for i in boats.size():
		boats[i].position.y = -.98 + sin(elapsed * 1.45 + i) * .12
		boats[i].rotation.z = cos(elapsed * .9 + i) * .056
