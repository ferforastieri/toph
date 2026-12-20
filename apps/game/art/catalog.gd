extends SceneTree

## Gera uma prancha por combinação com a mesma câmera e iluminação.
const HOUSE = preload("res://solmar/casa.tscn")

func _initialize() -> void:
	_render.call_deferred()

func _render() -> void:
	var world := WorldEnvironment.new()
	world.environment = Environment.new()
	var env := world.environment
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color("182a30")
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("bfdbef")
	env.ambient_light_energy = .53
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	root.add_child(world)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-42,-35,0)
	sun.light_color = Color("ffdfbd")
	sun.light_energy = .95
	sun.shadow_enabled = true
	root.add_child(sun)
	var camera := Camera3D.new()
	camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	camera.size = 14.9
	root.add_child(camera)
	camera.look_at_from_position(Vector3(8,10.6,18), Vector3(0,5.6,0))
	var sheet := Image.create(1800,1800,false,Image.FORMAT_RGB8)
	var variants := [
		["mare","jade","jade",true],
		["coral","cobre","cobre",true],
		["noite","anil","jade",true],
		["mel","mel","cobre",false],
	]
	for i in variants.size():
		var house = HOUSE.instantiate()
		var v: Array = variants[i]
		house.fachada = v[0]
		house.telhado = v[1]
		house.toldo = v[2]
		house.sacada = v[3]
		house.chamine_direita = i % 2 == 1
		root.add_child(house)
		for frame in 3:
			await RenderingServer.frame_post_draw
		var image := root.get_texture().get_image()
		image.convert(Image.FORMAT_RGB8)
		var tile := image.get_region(Rect2i((image.get_width()-900)/2,0,900,900))
		sheet.blit_rect(tile,Rect2i(0,0,900,900),Vector2i(i % 2, i / 2)*900)
		house.queue_free()
	var output := ProjectSettings.globalize_path("res://../art/review/oficina.jpg")
	quit(sheet.save_jpg(output,.96))
