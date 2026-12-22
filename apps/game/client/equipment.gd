extends Node3D

# Each skin combines a rig, a cloth dye and a set of interchangeable meshes.
const SKINS = {
	"warrior": ["Knight","a02622","sword",Vector3(1.26,1.01,.025)],
	"guardian": ["Monk","49b6cc","shield",Vector3(1.1,1.15,.07)],
	"thief": ["Rogue","9967ca","dagger",Vector3(.73,.72,.18)],
	"priest": ["Cleric","ffe292","staff",Vector3(1.11,.88,.07)],
	"wizard": ["Wizard","5687ff","orb",Vector3(1.14,.94,.04)],
	"archer": ["Ranger","5fd06b","bow",Vector3(.84,.8,.12)],
	"idoll": ["Ranger","ff7ec1","harp",Vector3(.96,1.1,.14)],
	"magician": ["Wizard","43fadb","crystal",Vector3(.9,1.03,.19)],
	"soldier": ["Warrior","70998b","rifle",Vector3(.79,.92,.02)]
}
# Horizontal drape, raised corners and split hem, in rig units.
const HEMS = {
	"warrior":Vector3(0,.22,0), "guardian":Vector3(0,-.16,.25),
	"thief":Vector3(-.33,.04,.32), "priest":Vector3(0,.32,0),
	"wizard":Vector3(0,.14,.09), "archer":Vector3(.18,.25,.04),
	"idoll":Vector3(.08,.09,.23), "magician":Vector3(-.09,-.21,.37),
	"soldier":Vector3(-.13,.0,.0)
}
const GOLD = Color("d6a05b")
const STEEL = Color("263845")
var tint: Color
static var finery := {}
static var knight_materials := {}
static var blade: ShaderMaterial

static func dress_knight(model: Node3D) -> void:
	if knight_materials.is_empty():
		var textures := {
			"Visage": preload("res://visage.jpg"), "Locks": preload("res://locks.png"),
			"Iris": preload("res://iris.png"), "Brows": preload("res://brows.png"),
			"Lashes": preload("res://lashes.png")
		}
		for part_name in textures:
			var material := StandardMaterial3D.new()
			material.albedo_texture = textures[part_name]
			if part_name=="Visage":
				material.albedo_color = Color("999997")
			elif part_name=="Locks":
				material.albedo_color = Color("fff1df")
			elif part_name=="Iris":
				material.albedo_color = Color("c5c4bb")
			material.roughness = .25 if part_name=="Iris" else .72
			if part_name in ["Locks","Brows","Lashes"]:
				if part_name=="Locks":
					material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR
					material.alpha_scissor_threshold = .52
				else:
					material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
					material.albedo_color.a = .88 if part_name=="Brows" else .57
				material.cull_mode = BaseMaterial3D.CULL_DISABLED
			knight_materials[part_name] = material
		var padding := StandardMaterial3D.new()
		padding.albedo_color = Color("272024")
		padding.roughness = .82
		knight_materials["Undercoat"] = padding
	for mesh in model.find_children("*","MeshInstance3D",true,false):
		mesh.material_override = knight_materials[String(mesh.name)]

static func piece(id: String) -> MeshInstance3D:
	if finery.is_empty():
		for catalog in [preload("res://Finery.glb"),preload("res://Armory.glb")]:
			var wardrobe: Node = catalog.instantiate()
			for item in wardrobe.find_children("*","MeshInstance3D",true,false):
				finery[String(item.name)] = item.mesh
			wardrobe.free()
	var instance := MeshInstance3D.new()
	instance.name = id
	instance.mesh = finery[id]
	if id=="weapon_sword":
		if not blade:
			blade = ShaderMaterial.new()
			blade.shader = preload("res://blade.gdshader")
			blade.set_shader_parameter("temper",preload("res://temper.png"))
		instance.material_override = blade
		return instance
	var surface := "steel"
	if id.begins_with("head_"):
		surface = "skin"
	elif id in ["collar_warrior","collar_guardian"]:
		surface = "steel"
	elif id.begins_with("collar_") or id.begins_with("belt_") or id.begins_with("drape_"):
		surface = "silk"
	elif id.begins_with("leather_") or id.begins_with("glove_"):
		surface = "leather"
	instance.material_override = preload("res://surfaces.gd").finish(surface)
	return instance

func equip(kind: String) -> void:
	add_child(piece("weapon_"+kind))

static func part(parent: Node3D, shape: Mesh, pos: Vector3, color: Color, glow := false) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = shape
	node.position = pos
	var mat := StandardMaterial3D.new()
	mat.albedo_color = color
	mat.metallic = .38
	mat.roughness = .42
	if glow:
		mat.emission_enabled = true
		mat.emission = color
		mat.emission_energy_multiplier = 1.4
	node.material_override = mat
	parent.add_child(node)
	return node

func gem(pos: Vector3, radius: float) -> void:
	var shape := SphereMesh.new()
	shape.radial_segments = 10
	shape.rings = 5
	shape.radius = radius
	shape.height = radius * 2.6
	part(self,shape,pos,tint,true)
