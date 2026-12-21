extends Node3D

const Town = preload("res://atlas/town.gd")
const Road = preload("res://atlas/road.gd")
const TITLES = {"marea":"Maréa", "corsaria":"Corsária"}
# paving, terrain, haze, sunlight, fog density, unpaved fraction
const PALETTE = {
	"solmar":    ["fff0cd","80a156","abc1d6",1.04,.00215,.61],
	"aurora":    ["fff4da","7f9b53","e5ceb3",1.17,.0035,.23],
	"umbra":     ["8b849a","584660","786393",.26,.013,.88],
	"nivalis":   ["deefff","fffaff","c0d9ee",.72,.004,1.],
	"serena":    ["ddc8b5","7d9452","c1d2d5",1.09,.005,.73],
	"faeloria":  ["f5dafa","82bd78","e3ceff",.95,.004,.76],
	"astralis":  ["97b6c5","9795a6","46739a",.45,.004,.51],
	"valdoria":  ["e9c699","97a94f","d7d4ac",1.13,.003,.95],
	"sapientia": ["ffdfb0","89aa53","bfd7c9",1.08,.0036,.86],
	"ignis":     ["886f6a","76554e","cf6441",.55,.008,.46],
	"feralia":   ["d6a769","749746","a3c493",1.12,.005,.97],
	"corsaria":  ["d6b291","ae985c","adccdb",.96,.004,.51],
	"marea":     ["8cc6bb","63afad","237d99",.76,.009,.5],
	"palmara":   ["ffd794","f5c882","b5e2dc",1.16,.003,.97],
	"kharun":    ["ffcc84","f9b857","edc18e",1.12,.004,1.],
}

var towns := {}
var roads: Array[Dictionary] = []
var active := {}
var last := Vector2.INF
var current: Dictionary
var trail: Dictionary
var solmar: Node3D
var sun: DirectionalLight3D
var sky := ShaderMaterial.new()

func setup(original: Node3D, light: DirectionalLight3D) -> void:
	solmar = original
	sun = light
	sky.shader = preload("res://atlas/sky.gdshader")
	sky.set_shader_parameter("panorama",preload("res://solmar/sky.jpg"))
	solmar.env.sky.sky_material = sky
	var ocean := PlaneMesh.new()
	ocean.size = Vector2(13000,13000)
	var sea := MeshInstance3D.new()
	sea.mesh = ocean
	sea.material_override = original._water(520)
	sea.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	sea.position.y = -1.2
	add_child(sea)
	var file := FileAccess.open("res://atlas/world.txt",FileAccess.READ)
	var town: Dictionary
	while file.get_position() < file.get_length():
		var row := file.get_line().split(" ",false)
		if row.is_empty() or row[0] == "#":
			continue
		if row[0] == "city":
			var center := Vector2(float(row[2]),float(row[3]))
			var half := Vector2(float(row[4]),float(row[5]))
			var id := row[1]
			town = {"id":id,"title":TITLES.get(id,id.capitalize()),"center":center,
				"bounds":Rect2(center-half,half*2),"plant":row[6],"lots":[],"exits":[],
				"palette":PALETTE[id],"chart":load("res://atlas/charts/%s.svg" % id)}
			if id == "solmar":
				town.bounds = original.bounds
				town.lots = original.landmarks
			towns[id] = town
		elif row[0] == "road":
			_read_road(row)
		elif row[0] == "cut":
			continue # The same banks are encoded in the blue channel of the relief map.
		else:
			var offset := Vector2(float(row[1]),float(row[2]))
			town.lots.append({"point":town.center+offset, "offset":offset,
				"model":row[0],"yaw":float(row[3]),"size":Vector2(float(row[4]),float(row[5])),
				"height":float(row[6]),"scale":float(row[7]),"stretch":float(row[8])})

func ground(point: Vector2) -> float:
	for town in towns.values():
		if town.id != "solmar" and town.bounds.has_point(point) and active.has(town.id):
			return active[town.id].height_at(point-town.center)
	return 0.

func _read_road(row: PackedStringArray) -> void:
	var points := PackedVector2Array()
	var lengths := PackedFloat32Array()
	var length := 0.0
	for i in range(4,row.size(),2):
		var point := Vector2(float(row[i]),float(row[i+1]))
		if points.size():
			length += points[-1].distance_to(point)
		points.append(point)
		lengths.append(length)
	var a: Dictionary = towns[row[1]]
	var b: Dictionary = towns[row[2]]
	a.exits.append({"point":points[0],"title":b.title,"length":length})
	b.exits.append({"point":points[-1],"title":a.title,"length":length})
	roads.append({"a":a,"b":b,"points":points,"lengths":lengths,"length":length,
		"width":float(row[3]),"bounds":Rect2(points[0],points[-1]-points[0]).grow(220)})

func _weather(a: Array, b: Array, t: float) -> void:
	var env: Environment = solmar.env
	sun.light_energy = lerpf(a[3],b[3],t)
	env.fog_density = lerpf(a[4],b[4],t)
	env.fog_light_color = Color(a[2]).lerp(Color(b[2]),t)
	var night := lerpf(float(a == PALETTE.astralis),float(b == PALETTE.astralis),t)
	var sea := lerpf(float(a == PALETTE.marea),float(b == PALETTE.marea),t)
	sky.set_shader_parameter("night",night)
	sky.set_shader_parameter("sea",sea)
	env.background_energy_multiplier = lerpf(minf(1.,pow(sun.light_energy,2.5)),1.,night+sea)
	env.fog_sky_affect = lerpf(.08,.74,smoothstep(.0022,.011,env.fog_density))
	env.ambient_light_color = Color("accbf1").lerp(env.fog_light_color,.56*(1.-smoothstep(.68,1.,sun.light_energy)))

func follow(p: Vector2) -> void:
	if p.distance_squared_to(last) < 4.:
		return
	last = p
	var keep := {}
	current = {}
	trail = {}
	var best := INF
	for town in towns.values():
		if town.bounds.grow(.01).has_point(p):
			current = town
		var nearby: bool = town.center.distance_squared_to(p) < 475.*475.
		if town.id == "solmar":
			solmar.visible = nearby
		elif nearby:
			keep[town.id] = true
			if not active.has(town.id):
				var district := Town.new()
				active[town.id] = district
				district.position = Vector3(town.center.x,0,town.center.y)
				add_child(district)
				district.build(town)
	for route in roads:
		if not route.bounds.grow(390).has_point(p):
			continue
		var points: PackedVector2Array = route.points
		for i in points.size()-1:
			var foot := Geometry2D.get_closest_point_to_segment(p,points[i],points[i+1])
			var distance := foot.distance_squared_to(p)
			if distance < best:
				best = distance
				trail = {"route":route,"index":i,"meters":route.lengths[i]+foot.distance_to(points[i])}
			if distance > 380.*380.:
				continue
			var key := "%s:%s:%d" % [route.a.id,route.b.id,i]
			keep[key] = true
			if not active.has(key):
				var stretch := Road.new()
				add_child(stretch)
				stretch.build(route,i)
				active[key] = stretch
	for key in active.keys():
		if not keep.has(key):
			active[key].queue_free()
			active.erase(key)
	if not current.is_empty():
		_weather(current.palette,current.palette,0)
	elif not trail.is_empty():
		var r: Dictionary = trail.route
		_weather(r.a.palette,r.b.palette,smoothstep(.25,.75,trail.meters/r.length))
