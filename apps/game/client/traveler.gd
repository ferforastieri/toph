extends Node3D

const Equipment = preload("res://equipment.gd")
var weapon := Equipment.new()
var last_action := 0
var swing := 0.
var rifle := false
var destination: Vector3
var animation: AnimationPlayer
var skeleton: Skeleton3D
var arm: int
var kind: String
var strings: Array[MeshInstance3D] = []
var grip: int
var nameplate: Label3D
var model: Node3D
var moving := false
var mantle := ShaderMaterial.new()
var pace := 0.0

func _attach(piece: Node3D, joint: String) -> void:
	var socket := BoneAttachment3D.new()
	skeleton.add_child(socket)
	socket.bone_name = joint
	socket.add_child(piece)
	piece.transform = skeleton.get_bone_global_rest(skeleton.find_bone(joint)).affine_inverse()

func spawn(player: Dictionary, self_player: bool) -> void:
	var skin: Array = Equipment.SKINS[player.archetype]
	var outfit: String = skin[0]
	kind = skin[2]
	rifle = kind == "rifle"
	model = load("res://%s.glb" % outfit).instantiate()
	var breadth := .64 if outfit in ["Warrior","Monk"] else .585
	model.scale = Vector3(breadth,.782,.62)
	if outfit=="Knight":
		model.scale = Vector3(.746,.807,.761)
		Equipment.dress_knight(model)
	model.rotation.y = PI
	add_child(model)
	model.add_child(weapon)
	weapon.equip(kind)
	skeleton = model.find_children("*","Skeleton3D",true,false)[0]
	if outfit=="Knight":
		_attach(Equipment.piece("helm_warrior"),"Head")
		_attach(Equipment.piece("arm_left"),"LowerArm.L")
		_attach(Equipment.piece("arm_right"),"LowerArm.R")
		_attach(Equipment.piece("drape_left"),"UpperLeg.L")
		_attach(Equipment.piece("drape_right"),"UpperLeg.R")
		_attach(Equipment.piece("gauntlet_right"),"Fist.R")
		_attach(Equipment.piece("gauntlet_left"),"Fist.L")
		_attach(Equipment.piece("sabaton_right"),"Foot.R")
		_attach(Equipment.piece("sabaton_left"),"Foot.L")
		_attach(Equipment.piece("greave_right"),"LowerLeg.R")
		_attach(Equipment.piece("greave_left"),"LowerLeg.L")
	else:
		_attach(Equipment.piece("head_"+player.archetype),"Head")
		_attach(Equipment.piece("glove_right"),"Fist.R")
		_attach(Equipment.piece("glove_left"),"Fist.L")
		_attach(Equipment.piece("boot_right"),"Foot.R")
		_attach(Equipment.piece("boot_left"),"Foot.L")
	_attach(Equipment.piece("collar_"+player.archetype),"Torso")
	_attach(Equipment.piece("belt_"+player.archetype),"Hips")
	if outfit in ["Warrior","Monk","Ranger"]:
		var guard := "leather_" if outfit=="Ranger" else "plate_"
		_attach(Equipment.piece(guard+"right"),"LowerLeg.R")
		_attach(Equipment.piece(guard+"left"),"LowerLeg.L")
	arm = skeleton.find_bone("LowerArm.R")
	grip = skeleton.find_bone("Weapon.R")
	if rifle:
		weapon.rotation.y = PI + .18
	elif kind == "bow":
		for i in 2:
			var thread := CylinderMesh.new()
			thread.top_radius = .004
			thread.bottom_radius = .004
			thread.radial_segments = 6
			strings.append(Equipment.part(weapon,thread,Vector3.ZERO,Color("ffe7a3")))
	elif kind == "harp":
		weapon.rotation.y = .22
	elif kind == "shield":
		weapon.rotation.y = PI
	var cape := preload("res://Manto.glb").instantiate()
	_attach(cape,"Torso")
	var cloth: MeshInstance3D = cape.find_children("*","MeshInstance3D",true,false)[0]
	mantle.shader = preload("res://mantle.gdshader")
	mantle.set_shader_parameter("dye",Color(skin[1]))
	# Length, flare and scallop height of the embroidered hem.
	mantle.set_shader_parameter("cut",skin[3])
	var index := Equipment.SKINS.keys().find(player.archetype)
	mantle.set_shader_parameter("crests",preload("res://crests.png"))
	mantle.set_shader_parameter("crest",Vector2(index%3,index/3))
	mantle.set_shader_parameter("silhouette",Equipment.HEMS[player.archetype])
	mantle.set_shader_parameter("embroidery", cloth.mesh.surface_get_material(0).albedo_texture)
	if OS.has_feature("web") and JavaScriptBridge.get_interface("window").matchMedia("(prefers-reduced-motion: reduce)").matches:
		mantle.set_shader_parameter("breeze", 0.0)
	cloth.material_override = mantle
	_contact_shadow()
	animation = model.find_child("AnimationPlayer", true, false)
	animation.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
	for clip in ["Idle", "Run", "Walk"]:
		animation.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
	animation.play("Idle")
	_pose(0.,0.)
	if not self_player:
		var label := Label3D.new()
		nameplate = label
		label.name = "Nameplate"
		label.position.y = 2.3
		label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		label.modulate = Color("fff3bf")
		label.font_size = 54
		label.outline_size = 10
		add_child(label)
	last_action = int(player.get("actionTick",0))
	target(player)
	position = destination

func _contact_shadow() -> void:
	var shadow := MeshInstance3D.new()
	var disc := PlaneMesh.new()
	disc.size = Vector2(1.28,.94)
	var mat := StandardMaterial3D.new()
	var gradient := GradientTexture2D.new()
	gradient.gradient = Gradient.new()
	gradient.gradient.colors = PackedColorArray([Color(.06,.04,.12,.64),Color(.09,.05,.12,0)])
	gradient.fill = GradientTexture2D.FILL_RADIAL
	gradient.fill_from = Vector2(.5,.5)
	gradient.fill_to = Vector2(1,.5)
	mat.albedo_texture = gradient
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	shadow.mesh = disc
	shadow.material_override = mat
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	shadow.position.y = .012
	add_child(shadow)

func target(player: Dictionary) -> void:
	destination = Vector3(player.x, 0, player.y)
	if nameplate:
		nameplate.text = "%s  ·  %d" % [player.name, player.level]
	if int(player.get("actionTick",0)) > last_action:
		last_action = int(player.actionTick)
		swing = 1.

func advance(delta: float) -> void:
	var offset := destination - position
	if offset.length() > 4:
		position = destination
		return
	position = position.lerp(destination, 1.0 - exp(-16.0 * delta))
	if offset.length() > .017:
		var heading := atan2(offset.x, offset.z)
		model.rotation.y = lerp_angle(model.rotation.y, heading, 1.0 - exp(-17.0 * delta))
		if not moving:
			animation.play("Run", .14)
			moving = true
	elif moving:
		animation.play("Idle", .19)
		moving = false
	pace = move_toward(pace, 1.0 if moving else 0.0, delta * 4)
	mantle.set_shader_parameter("pace", pace)
	swing = maxf(0.,swing-delta*(2.15 if kind=="sword" else 3.4))
	var strike := sin(swing*PI)
	model.rotation.x = 0. if kind=="sword" else strike*(.11 if rifle else .092)
	_pose(delta,strike)

func _pose(delta: float, strike: float) -> void:
	# Layer the attack over the current clip, then follow its actual hand socket.
	if kind=="sword":
		skeleton.reset_bone_poses()
	animation.advance(delta)
	if kind=="sword":
		_cut()
		return
	weapon.rotation.x = strike*(.22 if rifle else 1.6)
	weapon.rotation.z = .07*sin(Time.get_ticks_msec()*.013)*pace
	if kind in ["dagger","bow"]:
		weapon.rotation.z += .16*(1.-strike)
	elif kind in ["orb","crystal","staff","harp"]:
		weapon.rotation.z += .12*(1.-strike)
		weapon.rotation.x *= .36
	if rifle:
		_hold("R", grip, Vector3(-.19,1.578,.41-.07*strike))
		weapon.position = skeleton.get_bone_global_pose(grip).origin
		var support := weapon.position + weapon.basis*Vector3(0,-.052,-.35)
		_hold("L", skeleton.find_bone("Fist1.L"), support)
		return
	if kind=="bow":
		_draw_bow(strike)
		return
	var offhand := skeleton.find_bone("LowerArm.L")
	var guard := skeleton.get_bone_global_pose(offhand)
	var bend := .22
	match kind:
		"shield": bend = .53+.62*strike
		"dagger": bend = .82-.44*strike
		"crystal","orb","staff": bend = .58+1.18*strike
		"harp": bend = 1.18+.23*strike
	guard.basis = Basis(Vector3.RIGHT,-bend*(1.-.75*pace))*guard.basis
	skeleton.set_bone_global_pose(offhand,guard)
	var pose := skeleton.get_bone_global_pose(arm)
	var lift := .40
	match kind:
		"bow","shield": lift = .76
		"dagger": lift = .19
		"harp","crystal": lift = .93
		"staff","orb": lift = .52
	pose.basis = Basis(Vector3.RIGHT,-lift-.92*strike) * pose.basis
	skeleton.set_bone_global_pose(arm,pose)
	weapon.position = model.to_local(skeleton.to_global(skeleton.get_bone_global_pose(grip).origin))

func _cut() -> void:
	# Wind up, step into the cut, then recover. Fade the planted stance into Run.
	var t := 1.-swing
	var wind := smoothstep(0.,.26,t)*(1.-smoothstep(.26,.49,t))
	var drive := smoothstep(.26,.52,t)*(1.-smoothstep(.59,1.,t))
	var step := lerpf(.26,1.,smoothstep(.08,.49,t)*(1.-smoothstep(.64,1.,t)))*(1.-pace)
	if step>0.:
		_step_into_cut(step)
	var torso := skeleton.find_bone("Abdomen")
	var spine := skeleton.get_bone_global_pose(torso)
	spine.basis = Basis(Vector3.RIGHT,.23*drive)*Basis(Vector3.UP,.52*drive-.39*wind-.13*(1.-pace)*(1.-drive))*spine.basis
	skeleton.set_bone_global_pose(torso,spine)
	var ready := Vector3(-.46,1.19,.55)
	var target := ready.lerp(Vector3(-.77,2.06,.33),wind).lerp(Vector3(.02,1.29,1.25),drive)
	_hold("R",grip,target.lerp(skeleton.get_bone_global_pose(grip).origin,pace*(1.-drive-wind)))
	var hand := skeleton.find_bone("Fist1.L")
	var guard := Vector3(.41,1.34,.43).lerp(Vector3(.63,1.44,.16),wind).lerp(Vector3(.73,1.12,-.23),drive)
	_hold("L",hand,guard.lerp(skeleton.get_bone_global_pose(hand).origin,pace))
	weapon.position = skeleton.get_bone_global_pose(grip).origin
	weapon.rotation = Vector3(.44-1.03*wind+1.17*drive,.33*drive,.29+.26*wind-.49*drive)

func _step_into_cut(step: float) -> void:
	# The feet are children of Root on this rig. Solve knee bends towards their new targets.
	var body := skeleton.find_bone("Body")
	var hips := skeleton.get_bone_global_pose(body)
	hips.origin += Vector3(-.075,-.16,.23)*step
	skeleton.set_bone_global_pose(body,hips)
	for side in ["R","L"]:
		var sign_leg := 1. if side=="R" else -1.
		var foot := skeleton.find_bone("Foot."+side)
		var sole := skeleton.get_bone_global_pose(foot)
		sole.origin += Vector3(-.16*sign_leg,0.,.31*sign_leg+.1)*step
		skeleton.set_bone_global_pose(foot,sole)
		var thigh := skeleton.find_bone("UpperLeg."+side)
		var shin := skeleton.find_bone("LowerLeg."+side)
		var upper := skeleton.get_bone_global_pose(thigh)
		var lower := skeleton.get_bone_global_pose(shin)
		var offset := skeleton.get_bone_global_rest(shin).affine_inverse()*skeleton.get_bone_global_rest(foot).origin
		var ankle := lower*offset
		var leg_axis := upper.origin.direction_to(sole.origin)
		var distance := upper.origin.distance_to(sole.origin)
		var a := upper.origin.distance_to(lower.origin)
		var b := lower.origin.distance_to(ankle)
		var along := (a*a-b*b+distance*distance)/(2.*distance)
		var pole := Vector3(-sign_leg*.31,0.,1.).slide(leg_axis).normalized()
		var bend := leg_axis*along + pole*sqrt(maxf(0.,a*a-along*along))
		var turn := Basis(Quaternion(upper.origin.direction_to(lower.origin),bend.normalized()).slerp(Quaternion.IDENTITY,1.-step))
		upper.basis = turn*upper.basis
		skeleton.set_bone_global_pose(thigh,upper)
		var calf := lower.origin.direction_to(ankle)
		lower.origin = skeleton.get_bone_global_pose(shin).origin
		lower.basis = Basis(Quaternion(calf,lower.origin.direction_to(sole.origin)).slerp(Quaternion.IDENTITY,1.-step))*lower.basis
		skeleton.set_bone_global_pose(shin,lower)

func _draw_bow(strike: float) -> void:
	weapon.rotation = Vector3(.065*strike,.23+1.08*strike,.19*(1.-strike))
	var rest := skeleton.get_bone_global_pose(grip).origin + Vector3(-.07,.27,.24)
	_hold("R",grip,rest.lerp(Vector3(-.13,1.85,.841),strike))
	weapon.position = skeleton.get_bone_global_pose(grip).origin
	var nock := Vector3(.218+.436*strike,0.,0.)
	var left := skeleton.find_bone("Fist1.L")
	var target := weapon.position+weapon.basis*nock
	var idle := skeleton.get_bone_global_pose(left).origin
	_hold("L",left,idle.lerp(target,smoothstep(0.,.68,strike)))
	for i in 2:
		var tip := Vector3(.218,-.754 if i==0 else .754,0.)
		strings[i].position = (nock+tip)*.5
		strings[i].rotation.z = -atan2(nock.x-tip.x,nock.y-tip.y)
		strings[i].scale.y = nock.distance_to(tip)*.5

# Two-bone IK keeps both hands on the stock without stretching the skeleton.
func _hold(side: String, hand: int, target: Vector3) -> void:
	var upper := skeleton.find_bone("UpperArm."+side)
	var lower := skeleton.find_bone("LowerArm."+side)
	var shoulder := skeleton.get_bone_global_pose(upper)
	var elbow := skeleton.get_bone_global_pose(lower)
	var wrist := skeleton.get_bone_global_pose(hand)
	var a := shoulder.origin.distance_to(elbow.origin)
	var b := elbow.origin.distance_to(wrist.origin)
	var distance := clampf(shoulder.origin.distance_to(target),absf(a-b)+.001,a+b-.001)
	var axis := shoulder.origin.direction_to(target)
	var along := (a*a-b*b+distance*distance)/(2.*distance)
	var pole := Vector3(-.6 if side=="R" else .6,-1.,0.).slide(axis).normalized()
	var bend := axis*along + pole*sqrt(maxf(0.,a*a-along*along))
	shoulder.basis = Basis(Quaternion(shoulder.origin.direction_to(elbow.origin),bend.normalized()))*shoulder.basis
	skeleton.set_bone_global_pose(upper,shoulder)
	elbow = skeleton.get_bone_global_pose(lower)
	wrist = skeleton.get_bone_global_pose(hand)
	elbow.basis = Basis(Quaternion(elbow.origin.direction_to(wrist.origin),elbow.origin.direction_to(target)))*elbow.basis
	skeleton.set_bone_global_pose(lower,elbow)
