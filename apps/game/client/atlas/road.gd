extends "res://atlas/scenery.gd"

const LAND = [-44.,-28.,-18.,-12.,-8.,-5.6,-3.,0.,3.,5.6,8.,12.,18.,28.,44.]
const DECK = [-6.,-3.,0.,3.,6.]
const WAYSTATIONS = {
	"solmar":["coreto","feira","fruta"], "aurora":["colunata","aurora_loja"],
	"umbra":["cripta","pavilhao","lapides"], "nivalis":["iglu","nivalis_casa"],
	"serena":["serena_loja","serena_casa"], "faeloria":["lotus","cogumelos","faeloria_loja"],
	"astralis":["antena","hangar"], "valdoria":["celeiro","moinho","pavilhao"],
	"sapientia":["vitrais","sapientia_loja"], "ignis":["fundicao","ignis_loja"],
	"feralia":["totem","feralia_casa"], "corsaria":["guindaste","corsaria_loja"],
	"marea":["anemona","marea_casa"], "palmara":["totem","palmara_loja"],
	"kharun":["obelisco","bazar"]
}
var clearing := INF

func _side(points: PackedVector2Array, index: int) -> Vector2:
	var before := points[index]-points[maxi(index-1,0)]
	var after := points[mini(index+1,points.size()-1)]-points[index]
	var normal := (before.normalized()+after.normalized()).normalized().orthogonal()
	var tangent := after if after.length() else before
	return normal / normal.dot(tangent.normalized().orthogonal())

func _level(x: float, meters: float) -> float:
	var k := absf(x)
	if k <= 6:
		return 0.
	if k >= 44:
		return -2.
	var ridge := (k-6)*(.19+.12*sin(meters*.055+x*.1)+.096*cos(meters*.152+x))
	return ridge*smoothstep(11.,23.,absf(meters-clearing))

func build(route: Dictionary, index: int) -> void:
	var points: PackedVector2Array = route.points
	var first: Vector2 = points[index]
	var last: Vector2 = points[index+1]
	var tangent := (last-first).normalized()
	var left := _side(points,index)
	var right := _side(points,index+1)
	var heading := atan2(tangent.x,tangent.y)
	var length := last.distance_to(first)
	var meters: float = route.lengths[index]
	if index%5 == 2:
		clearing = meters+length*.5
	var rng := RandomNumberGenerator.new()
	rng.seed = hash([route.a.id,route.b.id,index])
	var town: Dictionary = route.a if index < 20 else route.b
	var bridge := index in [0,1,19,20,38,39]
	var profile := DECK if bridge else LAND
	var mesh := SurfaceTool.new()
	mesh.begin(Mesh.PRIMITIVE_TRIANGLES)
	var steps := ceili(length/4.)
	for j in steps+1:
		var t := float(j)/steps
		for k in profile.size():
			var x: float = profile[k]
			var y := meters+length*t
			var point := first.lerp(last,t) + left.lerp(right,t)*x
			mesh.set_uv(Vector2(x,y))
			mesh.add_vertex(flat(point,_level(x,y)))
			if j and k:
				var n := j*profile.size()+k
				var w := profile.size()
				for v in [n-w-1,n,n-1,n-w-1,n-w,n]:
					mesh.add_index(v)
	mesh.generate_normals()
	mesh.generate_tangents()
	var palette: Array = town.palette.duplicate()
	var blend := smoothstep(11,29,index)
	for ch in [0,1]:
		palette[ch] = Color(route.a.palette[ch]).lerp(Color(route.b.palette[ch]),blend).to_html(false)
	palette[5] = lerpf(route.a.palette[5],route.b.palette[5],blend)
	surface(mesh.commit(),Vector3.ZERO,paving(palette,false,bridge))
	if bridge:
		_bridge(first,last,left,right,length,heading)
	else:
		for sign: int in [-1,1]:
			var grassland: bool = town.id in ["solmar","aurora","serena","sapientia","valdoria","palmara","feralia","faeloria"]
			if grassland:
				for j in 12:
					var f := rng.randf_range(0.,1.)
					var lateral := rng.randf_range(6.92,8.67)*sign
					var edge := first.lerp(last,f)+left.lerp(right,f)*lateral
					place("capim",flat(edge,_level(lateral,meters+length*f)-.12),heading+PI/2,rng.randf_range(.6,1.45))
			for k in 14:
				var t := rng.randf_range(.05,.95)
				var x := rng.randf_range(8.6,20)*sign
				var point := first.lerp(last,t) + left.lerp(right,t)*x
				if index%5 == 2 and absf(t-.5)*length < 10:
					continue
				var at := flat(point,_level(x,meters+length*t)-.57)
				var variant: String = town.plant if k%3 else "rochas"
				if variant == "limoeiro":
					variant = "abeto" if k%2 else "prado"
				if variant == "rochas" and town.id == "ignis" and k%2:
					variant = "escoria"
				if k%4 == 3 and town.id in ["valdoria","sapientia"]:
					variant = "trigo"
				place(variant,at,rng.randf_range(0,TAU),rng.randf_range(.81,1.68))
			if index%2 == 0:
				var vista := (first+last)/2+tangent.orthogonal()*sign*165
				var ridge := place("serra",flat(vista,-3),heading+PI*.5)
				ridge.scale = Vector3(1.1,rng.randf_range(.34,1.26),.91)
			if index%5 == 2 and sign == (1 if index%2 else -1):
				var stop := (first+last)/2+tangent.orthogonal()*sign*15
				var models: Array = WAYSTATIONS[town.id]
				var model: String = models[rng.randi_range(0,models.size()-1)]
				place(model,flat(stop,-.04),heading-sign*PI*.5)
			if index%7 == 3 and sign == 1:
				var landmark := first.lerp(last,.66)+tangent.orthogonal()*32
				var tower: String = "farol" if town.id == "solmar" else town.id+"_farol"
				place(tower,flat(landmark,-.21),heading-PI*.5,1.25)
	if index in [0,10,19,29,39]:
		var t := .12 if index == 0 else (.88 if index == 39 else .5)
		var p := flat(first.lerp(last,t))
		var traveled := meters+t*length
		place("portico",p,heading)
		_sign(p,heading+PI,route.b.title,route.length-traveled)
		_sign(p,heading,route.a.title,traveled)

func _bridge(a: Vector2, b: Vector2, left: Vector2, right: Vector2, length: float, heading: float) -> void:
	var material := wood()
	var steps := ceili(length/5.)
	for sign in [-1,1]:
		var start := flat(a+left*sign*5.74)
		var end := flat(b+right*sign*5.74)
		beam(start-Vector3.UP*.36,end-Vector3.UP*.36,.64,.74,material)
		beam(start+Vector3.UP*1.16,end+Vector3.UP*1.16,.17,.14,material)
		beam(start+Vector3.UP*.63,end+Vector3.UP*.63,.11,.09,material)
		for j in steps:
			var point := start.lerp(end,float(j)/steps)
			beam(point-Vector3.UP*1.7,point+Vector3.UP*1.33,.28,.28,material)
			if j%5 == 2:
				place("lampiao",point,heading,.9)

func _sign(at: Vector3, heading: float, title: String, meters: float) -> void:
	var facing := Vector3.BACK.rotated(Vector3.UP,heading)
	var board := BoxMesh.new()
	board.size = Vector3(8.8,1.47,.19)
	var center := at+Vector3.UP*8.35+facing*.81
	var material := wood()
	material.albedo_color = Color("164453")
	surface(board,center,material).rotation.y = heading
	var text := Label3D.new()
	text.text = "%s   ·   %.1f km" % [title,meters/1000] if meters >= 100 else title
	text.modulate = Color("ffe0a0")
	text.font_size = 84
	text.outline_size = 7
	text.pixel_size = .009
	text.position = center+facing*.11
	text.rotation.y = heading
	add_child(text)
