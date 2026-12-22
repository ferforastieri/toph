extends Node3D

# Mob ids are stable within the four Solmar spawn slots.
const FORMS = ["wolf","bird","boar","drake"]
const FINISH = {"wolf":"fur","bird":"plume","boar":"leather","drake":"scale"}
const HEIGHTS = [2.08,2.78,1.85,2.98]
const NECKS = [Vector3(0,1.19,.62),Vector3(0,1.37,.36),Vector3(0,.98,.5),Vector3(0,1.66,.81)]
const TAILS = [Vector3(0,.95,-.8),Vector3(0,.99,-.62),Vector3(0,.73,-.73),Vector3(0,.99,-.62)]
static var meshes := {}
var form: String
var head: MeshInstance3D
var tail: MeshInstance3D
var jaw: MeshInstance3D
var legs: Array[MeshInstance3D] = []
var wings: Array[MeshInstance3D] = []
var phase := 0.

func setup(slot: int) -> void:
	if meshes.is_empty():
		var catalog := preload("res://Bestiary.glb").instantiate()
		for part in catalog.find_children("*","MeshInstance3D",true,false):
			meshes[String(part.name)] = part.mesh
		catalog.free()
	form = FORMS[slot]
	phase = slot*2.1
	var flying := form in ["bird","drake"]
	_part("body",Vector3.ZERO)
	head = _part("head",NECKS[slot])
	tail = _part("tail",TAILS[slot])
	if flying:
		wings.append(_part("left",Vector3(.19,1.12,.04)))
		wings.append(_part("right",Vector3(-.19,1.12,.04)))
	else:
		jaw = _part("jaw",Vector3(0,-.14,.235))
		jaw.reparent(head,false)
		var proportions := Vector3(1.,1.09,1.14) if form=="wolf" else Vector3(1.,.87,1.)
		for part in ["front_left","front_right","rear_left","rear_right"]:
			var joint := Vector3(0,.83,.373 if part.begins_with("front") else -.515)
			legs.append(_part(part,joint*proportions))
	pose(0.,0.,0.)

func _part(part: String, pivot: Vector3) -> MeshInstance3D:
	var item := MeshInstance3D.new()
	item.mesh = meshes[form+"_"+part]
	item.material_override = preload("res://surfaces.gd").finish(FINISH[form])
	item.name = part
	item.position = pivot
	add_child(item)
	return item

func pose(t: float, attack: float, hit: float) -> void:
	var beat := t+phase
	var breath := sin(beat*2.5)
	var strike := sin(attack*PI)
	var flinch := sin(hit*PI)
	position.z = strike*.35-flinch*.18
	rotation.z = .085*flinch
	head.rotation.y = .11*sin(beat*1.4)*(1.-strike)
	tail.rotation.y = .34*sin(beat*2.2)
	scale.y = 1.+.014*breath
	if jaw:
		jaw.rotation.x = .047+.038*breath+strike*(.73 if form=="wolf" else .32)
		for i in legs.size():
			var lead := 1. if i%2==0 else -1.
			var reach := (-.63 if i<2 else .46) if form=="wolf" else lead*.39
			legs[i].rotation.x = lead*.075+strike*reach+.23*flinch
			legs[i].rotation.z = lead*.067*strike
	match form:
		"wolf":
			position.y = strike*.23
			head.rotation.x = -.08+.055*breath+.37*strike-.28*flinch
			tail.rotation.x = .12*breath+strike*.24
		"boar":
			head.rotation.x = .18+.045*breath+.52*sin(TAU*attack)-.19*flinch
			tail.rotation.z = .5*sin(beat*4.)
			scale.y -= .09*strike
		"bird","drake":
			var swift := form=="bird"
			var flap := sin(beat*(5.9 if swift else 3.7))
			position.y = .18+.097*flap+.16*flinch-.24*strike
			rotation.x = .09*breath+.42*strike
			head.rotation.x = -.14*breath-.34*flinch
			tail.rotation.x = .16*sin(beat*3.)
			for wing in wings:
				wing.rotation.z = signf(wing.position.x)*(flap*(.52 if swift else .36)-.21*strike)
				wing.rotation.y = -signf(wing.position.x)*(.22+.14*breath)
