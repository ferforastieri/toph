extends SceneTree

const CLASSES = ["warrior","archer","soldier","thief","priest","guardian","wizard","magician","idoll"]

func _initialize() -> void:
	_capture.call_deferred()

func _capture() -> void:
	var camera := Camera3D.new()
	root.add_child(camera)
	camera.fov = 36.
	camera.position = Vector3(0,1.64,1.68)
	var sky := WorldEnvironment.new()
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color("294548")
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("c9e5fc")
	env.ambient_light_energy = .49
	sky.environment = env
	root.add_child(sky)
	for i in 2:
		var light := DirectionalLight3D.new()
		light.rotation_degrees = Vector3(-31,-34 if i==0 else 137,0)
		light.light_color = Color("ffe0c0" if i==0 else "a3d5ed")
		light.light_energy = 1.15 if i==0 else 2.
		root.add_child(light)
	var rear := "costas" in OS.get_cmdline_user_args()
	var beasts := "bestiario" in OS.get_cmdline_user_args()
	var arms := "armas" in OS.get_cmdline_user_args()
	var columns := 2 if beasts else 3
	if rear:
		camera.position = Vector3(0,1.07,3.65)
	var sheet: Image
	for i in columns*columns:
		var actor: Node3D
		if beasts:
			var beast := preload("res://beast.gd").new()
			beast.setup(i)
			beast.pose(.151,0.,0.)
			actor = beast
			actor.rotation.y = -.65 if i%2==0 else -.45
			camera.position = Vector3(0,1.64,4.19 if i%2==0 else 5.35)
			camera.look_at(Vector3(0,1.43 if i%2 else .83,0))
		else:
			var player := preload("res://traveler.gd").new()
			actor = player
		root.add_child(actor)
		if not beasts:
			actor.spawn({"archetype":CLASSES[i],"x":0,"y":0},true)
			actor.model.rotation.y = PI+.4 if rear else -.32
			if arms:
				camera.position = Vector3(0,1.04,3.8)
				actor.model.rotation.y = .78 if i==2 else -.29
		for frame in 3:
			await RenderingServer.frame_post_draw
		var photo := root.get_texture().get_image()
		photo.convert(Image.FORMAT_RGB8)
		var size := photo.get_size()
		if not sheet:
			sheet = Image.create_empty(size.x*columns,size.y*columns,false,Image.FORMAT_RGB8)
		sheet.blit_rect(photo,Rect2i(Vector2i.ZERO,size),Vector2i(i%columns,i/columns)*size)
		actor.free()
	var file := "costas" if rear else "retratos"
	if beasts or arms:
		file = "bestiario" if beasts else "armas"
	quit(sheet.save_jpg(ProjectSettings.globalize_path("res://../art/review/"+file+".jpg"),.95))
