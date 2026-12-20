extends Node3D

const OUTFITS = {
	"warrior": "Warrior", "guardian": "Monk", "thief": "Rogue", "priest": "Cleric",
	"wizard": "Wizard", "archer": "Ranger", "idoll": "Ranger", "magician": "Wizard"
}
var destination: Vector3
var animation: AnimationPlayer
var model: Node3D
var moving := false
var mantle := ShaderMaterial.new()
var pace := 0.0

func spawn(player: Dictionary, self_player: bool) -> void:
	var outfit: String = OUTFITS.get(player.archetype, "Ranger")
	model = load("res://%s.glb" % outfit).instantiate()
	model.scale = Vector3(.70, .775, .70)
	model.rotation.y = PI
	add_child(model)
	var cape := preload("res://Manto.glb").instantiate()
	model.add_child(cape)
	var shoulders := preload("res://solmar/ombreiras.glb").instantiate()
	model.add_child(shoulders)
	var cloth: MeshInstance3D = cape.find_children("*","MeshInstance3D",true,false)[0]
	mantle.shader = preload("res://mantle.gdshader")
	mantle.set_shader_parameter("embroidery", cloth.mesh.surface_get_material(0).albedo_texture)
	if OS.has_feature("web") and JavaScriptBridge.get_interface("window").matchMedia("(prefers-reduced-motion: reduce)").matches:
		mantle.set_shader_parameter("breeze", 0.0)
	cloth.material_override = mantle
	_contact_shadow()
	animation = model.find_child("AnimationPlayer", true, false)
	for clip in ["Idle", "Run", "Walk"]:
		animation.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
	animation.play("Idle")
	if not self_player:
		var label := Label3D.new()
		label.text = "%s  ·  %d" % [player.name, player.level]
		label.position.y = 2.3
		label.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		label.modulate = Color("fff3bf")
		label.font_size = 54
		label.outline_size = 10
		add_child(label)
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
