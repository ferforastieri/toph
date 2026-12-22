extends RefCounted

# Texture weights, contrast, metallic response, repeats per metre.
const FINISHES = {
	"fur":[Vector4(1,0,0,0),1.18,.0,1.96],
	"plume":[Vector4(.76,.24,0,0),.82,.09,2.4],
	"scale":[Vector4(.15,.74,.11,0),.87,.19,1.54],
	"leather":[Vector4(.21,0,.62,.17),1.14,.17,2.6],
	"steel":[Vector4(.08,0,.92,0),.89,.51,3.7],
	"silk":[Vector4(.08,0,.23,.69),.87,.11,3.9],
	"skin":[Vector4(.48,0,.12,.4),.34,.0,4.2]
}
static var materials := {}

static func finish(kind: String) -> ShaderMaterial:
	if not materials.has(kind):
		var mat := ShaderMaterial.new()
		mat.shader = preload("res://surface.gdshader")
		mat.set_shader_parameter("atlas",preload("res://surfaces.png"))
		var settings: Array = FINISHES[kind]
		mat.set_shader_parameter("channel",settings[0])
		mat.set_shader_parameter("detail",settings[1])
		mat.set_shader_parameter("metal",settings[2])
		mat.set_shader_parameter("frequency",settings[3])
		materials[kind] = mat
	return materials[kind]
