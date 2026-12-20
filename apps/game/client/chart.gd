extends Control

var streets: Array[Dictionary]
var bounds: Rect2
var fountain: Vector2
var travelers: Dictionary
var local_id: String
var yaw := 0.0
var stick := Vector2.ZERO
var thumb := Vector2.ZERO
var touch := false

func _draw() -> void:
	var center := Vector2(size.x - 111, 120)
	var edge := Color("d9bb82")
	var deep := Color(.025,.12,.17,.92)
	draw_circle(center, 93, deep)
	draw_arc(center, 91, 0, TAU, 96, edge, 2, true)
	draw_arc(center, 86, 0, TAU, 96, Color("ae8143"), 1, true)
	var ratio := 168.0 / bounds.size.length()
	var quay := Rect2(center - bounds.size*ratio*.5,bounds.size*ratio)
	draw_rect(quay, Color("ad9a76"))
	draw_rect(quay.grow(-2),Color("dcc69c"))
	var plaza := quay.position + (fountain - bounds.position)*ratio
	draw_circle(plaza,9*ratio,Color("be9b68"),false,1.2,true)
	for d in [-1,1]:
		var x: float = plaza.x + 4.7*ratio*d
		draw_line(Vector2(x,quay.position.y),Vector2(x,quay.end.y),Color("b89c6a"),.8,true)
	for entry in streets:
		var p: Vector2 = quay.position + (entry.point - bounds.position)*ratio
		var extent: Vector2 = entry.size * ratio
		if extent.x < .8:
			continue
		if extent.y:
			var roof := Rect2(p-extent,extent*2)
			draw_rect(roof, Color("694933"))
			draw_rect(roof.grow(-.6), Color("98684a") if extent.x > 3 else Color("375166"))
			if extent.x > 3:
				draw_line(roof.position, p, Color("c69565"),1,true)
				draw_line(p, roof.end, Color("c69565"),1,true)
		elif extent.x > 1:
			draw_circle(p, extent.x, Color("198374") if extent.x < 2 else Color("218fbd"))
	for id in travelers:
		var pos: Vector3 = travelers[id].position
		var pt := quay.position + (Vector2(pos.x,pos.z)-bounds.position)*ratio
		if id == local_id:
			draw_set_transform(pt,-yaw)
			var arrow := PackedVector2Array([Vector2(0,-11),Vector2(7,7),Vector2(0,4),Vector2(-7,7)])
			draw_colored_polygon(arrow, Color("5bffcd"))
			arrow.append(arrow[0])
			draw_polyline(arrow, deep, 2, true)
			draw_set_transform(Vector2.ZERO)
		else:
			draw_circle(pt,3,Color.WHITE)
	draw_string(ThemeDB.fallback_font,center+Vector2(-6,-74),"N",0,-1,15,edge)
	draw_string(ThemeDB.fallback_font,center+Vector2(-64,81),"SOLMAR",HORIZONTAL_ALIGNMENT_CENTER,128,14,edge)
	if touch:
		draw_circle(stick,82,Color(0,.1,.12,.4))
		draw_arc(stick,82,0,TAU,60,edge,3,true)
		draw_circle(stick+thumb*59,29,Color(.5,1,.86,.76))
