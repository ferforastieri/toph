extends "res://atlas/scenery.gd"

var field: Image
var half: Vector2
const GARDENS = {
	"aurora":["prado"], "umbra":["amanita","capim"], "nivalis":["azevinho"],
	"serena":["prado"], "faeloria":["prado","heliconia"], "valdoria":["capim","prado"],
	"sapientia":["prado","capim"], "ignis":["escoria"], "feralia":["heliconia","capim"],
	"corsaria":["agave"], "marea":["gorgonia"], "palmara":["heliconia","agave"],
	"kharun":["agave"]
}

func height_at(p: Vector2) -> float:
	var uv := ((p+half)*2.-Vector2.ONE*.5).clamp(Vector2.ZERO,half*4-Vector2.ONE*1.001)
	var i := int(uv.x)
	var j := int(uv.y)
	var top := lerpf(field.get_pixel(i,j).g,field.get_pixel(i+1,j).g,uv.x-i)
	var bottom := lerpf(field.get_pixel(i,j+1).g,field.get_pixel(i+1,j+1).g,uv.x-i)
	return (lerpf(top,bottom,uv.y-j)*255.-32.)/8.

func build(town: Dictionary) -> void:
	var extent: Vector2 = town.bounds.size
	half = extent*.5
	var texture: Texture2D = load("res://atlas/%s.png" % town.id)
	field = texture.get_image()
	if field.is_compressed():
		field.decompress()
	var floor_mesh := PlaneMesh.new()
	# Continue the land past the collision boundary, leaving gaps for the bridges.
	var apron := 0. if town.id in ["serena","palmara","astralis"] else 48.
	floor_mesh.size = extent+Vector2.ONE*apron*2.
	floor_mesh.subdivide_width = int(floor_mesh.size.x)-1
	floor_mesh.subdivide_depth = int(floor_mesh.size.y)-1
	var mat := paving(town.palette,true)
	mat.set_shader_parameter("extent",extent)
	mat.set_shader_parameter("apron",apron)
	mat.set_shader_parameter("wear",_wear(town,extent))
	mat.set_shader_parameter("plan",texture)
	mat.set_shader_parameter("region",["aurora","umbra","nivalis","serena","faeloria","astralis",
		"valdoria","sapientia","ignis","feralia","corsaria","marea","palmara","kharun"].find(town.id))
	var floor_node := surface(floor_mesh,Vector3.ZERO,mat)
	floor_node.extra_cull_margin = 34
	town.chart = _miniature(town)
	var body := StaticBody3D.new()
	add_child(body)
	for entry in town.lots:
		var at := flat(entry.offset,height_at(entry.offset))
		if entry.model == "galeao":
			at.y = -1.19
		elif entry.model == "trapiche":
			at.y = .035
		if entry.model != "post":
			var piece := place(entry.model,at,deg_to_rad(entry.yaw),entry.scale)
			piece.scale.y *= entry.stretch
			if entry.model == "lampiao":
				var glow := QuadMesh.new()
				glow.size = Vector2.ONE*2
				var flare := ShaderMaterial.new()
				flare.shader = preload("res://solmar/glow.gdshader")
				surface(glow,at+Vector3.UP*3.5,flare).cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			elif entry.model == "barril":
				place("lanterna",at+Vector3.UP*.89)
			elif entry.model == town.plant and town.id in ["serena","faeloria","valdoria","palmara","sapientia","feralia"]:
				place("canteiro",at,entry.yaw,entry.scale)
			if entry.model in ["abeto","abeto_neve","jacaranda","cerejeira","limoeiro"]:
				var crown := CollisionShape3D.new()
				var sphere := SphereShape3D.new()
				sphere.radius = (5. if entry.model in ["cerejeira","jacaranda"] else 3.5)*entry.scale
				crown.shape = sphere
				crown.position = at+Vector3.UP*sphere.radius*1.48
				body.add_child(crown)
		if entry.height > 0:
			var col := CollisionShape3D.new()
			if entry.size.y == 0:
				var cylinder := CylinderShape3D.new()
				cylinder.radius = entry.size.x
				cylinder.height = entry.height
				col.shape = cylinder
			else:
				var block := BoxShape3D.new()
				block.size = Vector3(entry.size.x*2,entry.height,entry.size.y*2)
				col.shape = block
			col.position = at+Vector3.UP*entry.height*.5
			body.add_child(col)
	_horizon(town)
	_features(town)
	_gardens(town)

func _gardens(town: Dictionary) -> void:
	if not GARDENS.has(town.id):
		return
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(town.id+"garden")
	var groups := {}
	var lush: bool = town.id in ["marea","feralia","faeloria","palmara"]
	var river: bool = town.id in ["kharun","feralia","faeloria","sapientia","valdoria"]
	for i in (2900 if lush else 1600):
		var x := rng.randi_range(4,field.get_width()-5)
		var z := rng.randi_range(4,field.get_height()-5)
		var soil := field.get_pixel(x,z)
		if soil.r>.27 or soil.b>.51:
			continue
		var verge := soil.r>.004 or soil.b>.085
		if not verge and rng.randf()>(.12 if lush else .05):
			continue
		var models: Array = GARDENS[town.id]
		var model: String = models[rng.randi_range(0,models.size()-1)]
		if river and soil.b>.19:
			model = "junco"
		var p := Vector2(x,z)*.5-half
		var factor := rng.randf_range(.4,1.07) if verge else rng.randf_range(.69,1.33)
		if town.id == "marea":
			factor *= 1.28
		var basis := Basis(Vector3.UP,rng.randf_range(0.,TAU)).scaled(Vector3.ONE*factor)
		if not groups.has(model):
			groups[model] = []
		groups[model].append(Transform3D(basis,flat(p,height_at(p)-.11)))
	# One batch per species; these small plants have no blocking footprint.
	for model in groups:
		var specimen: Node3D = load("res://atlas/%s.glb" % model).instantiate()
		var batch := MultiMesh.new()
		batch.transform_format = MultiMesh.TRANSFORM_3D
		batch.mesh = specimen.find_children("*","MeshInstance3D",true,false)[0].mesh
		specimen.free()
		batch.instance_count = groups[model].size()
		for i in batch.instance_count:
			batch.set_instance_transform(i,groups[model][i])
		var display := MultiMeshInstance3D.new()
		display.multimesh = batch
		display.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		display.visibility_range_end = 180.
		add_child(display)

func _miniature(town: Dictionary) -> Texture2D:
	var image := field.duplicate() as Image
	image.resize(128,128,Image.INTERPOLATE_BILINEAR)
	var land := Color(town.palette[1]).lerp(Color("bba47c"),.58)
	for i in 128:
		for j in 128:
			var pixel := image.get_pixel(i,j)
			var color := land.darkened(.25).lerp(land,pixel.g)
			if pixel.b > .8:
				color = Color("397c93") if town.id != "ignis" else Color("cd552f")
			elif pixel.r > .38:
				color = Color("f4dfb3")
			image.set_pixel(i,j,color)
	return ImageTexture.create_from_image(image)

func _features(town: Dictionary) -> void:
	if town.id == "serena":
		# Timber towers sit on separate crags above the mist.
		for ridge in [[0,0,20],[-61,0,21],[62,0,21],[0,-74,25],[61,-70,21],[-58,73,22],[0,65,21]]:
			var center := Vector2(ridge[0],ridge[1])
			var height := height_at(center)
			var crag := place("penhasco",flat(center,height-1.2),center.angle())
			crag.scale = Vector3(ridge[2]/20.,1.,ridge[2]/20.)
		for link in [[0,-14,0,-54],[-59,17,-59,56],[58,-18,58,-56],[0,14,0,54],
				[-46,64,-11,64],[9,-63,45,-63]]:
			_suspension(Vector2(link[0],link[1]),Vector2(link[2],link[3]))
	if town.id in ["faeloria","feralia"]:
		var pos := Vector2(11,-54) if town.id == "faeloria" else Vector2(-86,9)
		var yaw := 0. if town.id == "faeloria" else PI/2
		place("cascata",flat(pos),yaw)
		var fall := QuadMesh.new()
		fall.size = Vector2(8,21)
		var material := ShaderMaterial.new()
		material.shader = preload("res://atlas/cascade.gdshader")
		material.set_shader_parameter("flow",preload("res://solmar/waves.jpg"))
		var curtain := surface(fall,flat(pos,9.)+Vector3.BACK.rotated(Vector3.UP,yaw)*11.2,material)
		curtain.rotation.y = yaw
		curtain.rotate_object_local(Vector3.RIGHT,-.22)
		curtain.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if town.id == "faeloria":
			var arc := QuadMesh.new()
			arc.size = Vector2(93,47)
			var rainbow := ShaderMaterial.new()
			rainbow.shader = preload("res://atlas/cascade.gdshader")
			rainbow.set_shader_parameter("rainbow",true)
			surface(arc,Vector3(14,26,-58),rainbow)

func _suspension(a: Vector2,b: Vector2) -> void:
	var side := (b-a).normalized().orthogonal()
	var mat := wood()
	for sign_value: int in [-1,1]:
		var last: Vector3
		for j in 17:
			var t := j/16.
			var p := a.lerp(b,t)+side*sign_value*3.33
			var deck := flat(p,height_at(p))
			var rope := deck+Vector3.UP*(1.4+3.7*pow(2*t-1,2))
			if j:
				beam(last,rope,.19,.19,mat)
			if j%2==0:
				var width := .44 if j==0 or j==16 else .11
				beam(deck-Vector3.UP*.26,rope+Vector3.UP*.31,width,width,mat)
			last = rope

func _wear(town: Dictionary, extent: Vector2) -> Texture2D:
	# A small contact mask follows the actual lots even beyond the shadow cascade.
	var mask := Image.create(256,256,false,Image.FORMAT_L8)
	mask.fill(Color.WHITE)
	var pixels := Vector2.ONE*256/extent
	for lot in town.lots:
		if lot.size.x < .6:
			continue
		var center: Vector2 = (lot.offset+extent*.5)*pixels
		var span: Vector2 = lot.size*pixels
		if span.y == 0:
			span.y = span.x
		var bounds := Rect2i(Rect2(center-span,span*2).grow(6)).intersection(Rect2i(0,0,256,256))
		for x in range(bounds.position.x,bounds.end.x):
			for y in range(bounds.position.y,bounds.end.y):
				var d := (Vector2(x,y)-center).abs()
				var r := d.length()-span.x if lot.size.y == 0 else (d-span).max(Vector2.ZERO).length()
				var value := .44+.56*smoothstep(-.8,5.,r)
				if value < mask.get_pixel(x,y).r:
					mask.set_pixel(x,y,Color(value,value,value))
	return ImageTexture.create_from_image(mask)

func _horizon(town: Dictionary) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = town.id.hash()
	var maritime: bool = town.id in ["corsaria","palmara","marea","faeloria"]
	for i in 24:
		var angle := i*TAU/24
		var ray := Vector3(sin(angle),0,cos(angle))
		var height := rng.randf_range(.65,1.4)
		if town.id in ["serena","nivalis"]:
			height *= 1.82
		if i % 6 in [2,3,4]:
			var distance := rng.randf_range(185,274)
			if town.id == "astralis":
				var asteroid := place("rochas",ray*distance+Vector3.UP*rng.randf_range(17,85),angle)
				asteroid.rotation.x = angle
				asteroid.scale = Vector3.ONE*rng.randf_range(1.8,7.)
				continue
			var island := place("ilha",ray*distance-Vector3.UP,angle)
			island.scale = Vector3(3.5,height*2.3,3.6)
			if not maritime or i%6 == 3:
				var ridge := place("serra",ray*353,angle)
				ridge.scale = Vector3(1.2,height,1.4)
			if town.id == "ignis":
				place("vulcao",ray*distance,angle,2.7)
			elif town.id == "kharun":
				place("piramide",ray*distance,angle,4)
			elif town.id == "serena":
				var crest := ray*distance+Vector3.UP*height*27
				var cliff := place("penhasco",crest,angle)
				cliff.scale = Vector3(1.45,height,1.41)
				place("serena_casa",crest,angle+PI,1.65)
			elif town.id == "aurora":
				place("encosta",ray*distance,angle+PI)
			else:
				for j in 6:
					var point := ray*(distance-35)+Vector3.RIGHT.rotated(Vector3.UP,angle)*(j-3)*8
					place(town.plant,point,angle+j,2.7)
			if maritime:
				place("barco",ray*138-Vector3.UP,angle+1.1,rng.randf_range(1.1,2.5))
	if town.id in ["marea","nivalis","ignis","faeloria","feralia","kharun","serena"]:
		var water := PlaneMesh.new()
		water.size = Vector2(780,780)
		var mat := StandardMaterial3D.new()
		mat.albedo_texture = preload("res://solmar/materiais/cliff.jpg")
		mat.uv1_scale = Vector3(38,38,1)
		mat.roughness = .21
		mat.albedo_color = Color({"marea":"31cec9","nivalis":"b0e2fc","ignis":"f14413",
			"serena":"ecdfbb","kharun":"139780","feralia":"518487","faeloria":"40dcb8"}[town.id])
		mat.emission_enabled = true
		mat.emission = mat.albedo_color
		mat.emission_energy_multiplier = .55
		surface(water,Vector3.DOWN*.96,mat)
