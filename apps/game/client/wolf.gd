extends Node3D

var rig: Skeleton3D
static var materials := {}

func setup() -> void:
	var model := preload("res://Direwolf.glb").instantiate()
	add_child(model)
	model.scale = Vector3(.434,.331,.39)
	rig = model.find_children("*","Skeleton3D",true,false)[0]
	if materials.is_empty():
		for part in ["Pelt","Mask","Ruff","Fangs","Paws","Ears"]:
			if part in ["Pelt","Ruff","Ears","Fangs"]:
				var fur := ShaderMaterial.new()
				fur.shader = preload("res://coat.gdshader")
				fur.set_shader_parameter("fibers",preload("res://tuft.png") if part=="Ruff" else preload("res://pelt.png"))
				fur.set_shader_parameter("fringe",part=="Ruff")
				materials[part] = fur
			else:
				var material := StandardMaterial3D.new()
				material.vertex_color_use_as_albedo = true
				material.vertex_color_is_srgb = true
				material.roughness = .5
				materials[part] = material
	for mesh in model.find_children("*","MeshInstance3D",true,false):
		mesh.material_override = materials[String(mesh.name)]

func _turn(joint: String, pitch: float, yaw := 0.) -> void:
	var index := rig.find_bone(joint)
	var pose := rig.get_bone_global_pose(index)
	pose.basis = Basis(Vector3.UP,yaw)*Basis(Vector3.RIGHT,pitch)*pose.basis
	rig.set_bone_global_pose(index,pose)

func pose(t: float, attack: float, flinch: float) -> void:
	rig.reset_bone_poses()
	var phase := 1.-attack
	var crouch := smoothstep(0.,.19,phase)*(1.-smoothstep(.19,.35,phase))
	var reach := smoothstep(.19,.48,phase)*(1.-smoothstep(.55,.95,phase))
	var lift := sin(PI*smoothstep(.21,.88,phase))
	var breath := sin(t*2.5)
	position = Vector3(0,.24*lift,.39*reach-.088*crouch-.16*flinch)
	_turn("neck base",.21*crouch-.18*reach+.018*breath)
	_turn("neck Top",.13+.12*reach-.22*flinch)
	_turn("Head",-.096+.16*reach-.025*breath,.14*sin(t*1.4)*(1.-reach))
	_turn("Jaw",.024+.017*breath+.59*reach+.16*crouch)
	_turn("Tail Base",-.66+.29*reach,.25*sin(t*2.1))
	_turn("Tail Middle 1",-.27+.05*breath,.21*sin(t*2.1-.63))
	_turn("Tail middle 2",.25+.22*reach,.19*sin(t*2.1-1.13))
	for side in ["L","R"]:
		var lead := 1. if side=="L" else -1.
		_turn("front humerus."+side,(-.64+.13*lead)*lift+.12*crouch)
		_turn("front metacarpals."+side,-.28*reach+.24*crouch)
		_turn("front paw."+side,.47*reach)
		_turn("femur."+side,(.58+lead*.085)*lift-.16*crouch)
		_turn("tarsals."+side,.22*reach+.3*crouch)
		_turn("back metacarpals."+side,-.26*reach-.21*crouch)
