extends Control

const EDGE = Color("d9bb82")
const DEEP = Color(.025,.12,.17,.95)
const JADE = Color("5bffcd")
var atlas: Node3D
var travelers: Dictionary
var local_id: String
var yaw := 0.0
var stick := Vector2.ZERO
var thumb := Vector2.ZERO
var touch := false
var expanded := false

func toggle(event: InputEvent) -> bool:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_M or (event.keycode == KEY_ESCAPE and expanded):
			expanded = not expanded
			return true
	if event is InputEventScreenTouch or (event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT):
		if event.pressed and (expanded or event.position.distance_to(Vector2(size.x-111,120)) < 96):
			expanded = not expanded
			return true
	return false

func _label(point: Vector2, text: String, color := EDGE, font_size := 15) -> void:
	draw_string(ThemeDB.fallback_font,point-Vector2(93,0),text,HORIZONTAL_ALIGNMENT_CENTER,186,font_size,color)

func _arrow(pt: Vector2) -> void:
	draw_set_transform(pt,-yaw)
	var arrow := PackedVector2Array([Vector2(0,-11),Vector2(7,7),Vector2(0,4),Vector2(-7,7)])
	draw_colored_polygon(arrow,JADE)
	arrow.append(arrow[0])
	draw_polyline(arrow,DEEP,2,true)
	draw_set_transform(Vector2.ZERO)

func _draw() -> void:
	if not travelers.has(local_id):
		return
	var pos: Vector3 = travelers[local_id].position
	var player := Vector2(pos.x,pos.z)
	if expanded:
		_world(player)
	else:
		var center := Vector2(size.x-111,120)
		draw_circle(center,93,DEEP)
		draw_texture_rect(preload("res://atlas/compass.png"),Rect2(center-Vector2.ONE*108,Vector2.ONE*216),false)
		_label(center+Vector2(0,-69),"N")
		if not atlas.current.is_empty():
			_town(center,atlas.current)
		elif not atlas.trail.is_empty():
			_route(center,player,atlas.trail)
	if touch:
		draw_circle(stick,82,Color(0,.1,.12,.4))
		draw_arc(stick,82,0,TAU,60,EDGE,3,true)
		draw_circle(stick+thumb*59,29,Color(.5,1,.86,.76))

func _world(player: Vector2) -> void:
	var unit := minf((size.x-240)/10100.,(size.y-220)/5050.)
	var center := size/2
	var box := Rect2(center-Vector2(5100,2600)*unit-Vector2(85,60),Vector2(10200,5200)*unit+Vector2(170,120))
	draw_rect(box,DEEP)
	draw_rect(box,EDGE,false,2)
	draw_rect(box.grow(-6),Color("846941"),false,1)
	for route in atlas.roads:
		var points := PackedVector2Array()
		for p in route.points:
			points.append(center+p*unit)
		draw_polyline(points,EDGE,3,true)
		var mid: Vector2 = points[points.size()>>1]
		draw_rect(Rect2(mid-Vector2(32,12),Vector2(64,24)),DEEP)
		_label(mid+Vector2(0,5),"%.1f km" % (route.length/1000),EDGE,14)
	for town in atlas.towns.values():
		var mark: Vector2 = center+town.center*unit
		draw_circle(mark,12,EDGE)
		draw_circle(mark,9,Color(town.palette[1]))
		draw_rect(Rect2(mark+Vector2(-56,15),Vector2(112,24)),DEEP)
		_label(mark+Vector2(0,33),town.title,JADE if town == atlas.current else Color.WHITE,17)
	_arrow(center+player*unit)
	_label(Vector2(box.end.x-32,box.position.y+36),"×",EDGE,29)

func _town(center: Vector2, town: Dictionary) -> void:
	var bounds: Rect2 = town.bounds
	var ratio := 158.0/bounds.size.length()
	var quay := Rect2(center-bounds.size*ratio*.5,bounds.size*ratio)
	draw_rect(quay,Color("ad9a76"))
	if town.has("chart"):
		draw_texture_rect(town.chart,quay.grow(-1),false)
	else:
		draw_rect(quay.grow(-2),Color("dcc69c"))
	var plaza: Vector2 = atlas.solmar.fountain if town.id == "solmar" else town.center
	if town.id == "solmar":
		draw_circle(center+(plaza-bounds.get_center())*ratio,9*ratio,Color("be9b68"),false,1.2,true)
	for entry in town.lots:
		var p: Vector2 = quay.position+(entry.point-bounds.position)*ratio
		var extent: Vector2 = entry.size*ratio
		if extent.x < .8:
			continue
		if extent.y:
			var roof := Rect2(p-extent,extent*2)
			draw_rect(roof,Color("694933"))
			draw_rect(roof.grow(-.6),Color("98684a") if extent.x > 2 else Color("375166"))
			if extent.x > 2:
				draw_line(roof.position,p,Color("c69565"),1,true)
				draw_line(p,roof.end,Color("c69565"),1,true)
		else:
			draw_circle(p,extent.x,Color("198374") if extent.x < 2 else Color("875643"))
	for gate in town.exits:
		var point: Vector2 = center+(gate.point-bounds.get_center())*ratio
		draw_circle(point,5,DEEP)
		draw_circle(point,3.2,JADE)
	for id in travelers:
		var pos: Vector3 = travelers[id].position
		var pt := center+(Vector2(pos.x,pos.z)-bounds.get_center())*ratio
		if id == local_id:
			_arrow(pt)
		elif pt.distance_to(center)<84:
			draw_circle(pt,3,Color.WHITE)
	_label(center+Vector2(0,80),town.title.to_upper(),EDGE,14)

func _route(center: Vector2, player: Vector2, trail: Dictionary) -> void:
	var route: Dictionary = trail.route
	var points: PackedVector2Array = route.points
	var road := PackedVector2Array()
	for i in range(maxi(0,trail.index-3),mini(points.size(),trail.index+5)):
		var v := (points[i]-player)*.56
		road.append(center+v.limit_length(64))
	draw_polyline(road,Color("dfbf86"),9,true)
	draw_polyline(road,Color("906645"),4,true)
	_arrow(center)
	draw_rect(Rect2(center+Vector2(-94,98),Vector2(188,53)),DEEP)
	_label(center+Vector2(0,119),"%s · %d m" % [route.a.title,roundi(trail.meters)])
	_label(center+Vector2(0,141),"%s · %d m" % [route.b.title,roundi(route.length-trail.meters)])
