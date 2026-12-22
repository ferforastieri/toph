extends SceneTree

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var scene = preload("res://main.tscn").instantiate()
	root.add_child(scene)
	scene.set_process(false)
	scene.chart.hide()
	scene.actors.local.hide()
	var hero = preload("res://traveler.gd").new()
	scene.add_child(hero)
	hero.spawn({"archetype":"warrior","x":0,"y":0},true)
	hero.mantle.set_shader_parameter("breeze",0.)
	var wolf := preload("res://beast.gd").new()
	scene.add_child(wolf)
	wolf.setup(0)
	wolf.hide()
	var camera: Camera3D = scene.camera
	camera.fov = 28.
	var steps := [
		["corpo",Vector3(-.58,1.19,-4.62),Vector3(.13,1.01,0)],
		["rosto",Vector3(-.32,1.75,-1.05),Vector3(0,1.72,0)],
		["perfil",Vector3(-3.32,1.14,-2.94),Vector3(0,1.06,-.16)],
		["espada",Vector3(.24,1.26,-1.69),Vector3(.39,1.057,-.37)],
		["golpe",Vector3(-6.53,1.18,-2.45),Vector3(0,.98,-.74)],
		["lobo",Vector3(-4.4,1.39,5.56),Vector3(0,.85,.33)],
		["bote",Vector3(-6.45,1.36,5.68),Vector3(0,.91,.62)],
		["focinho",Vector3(-.76,1.46,2.97),Vector3(0,1.27,1.36)],
	]
	for step in steps:
		if OS.get_cmdline_user_args().size() and step[0] not in OS.get_cmdline_user_args():
			continue
		if step[0]=="golpe":
			hero.swing = .5
			hero.advance(0.)
		if step[0] in ["lobo","bote","focinho"]:
			hero.hide()
			wolf.show()
			wolf.pose(.31,.49 if step[0]=="bote" else 0.,0.)
		camera.position = step[1]
		camera.look_at(step[2])
		for frame in 3:
			await RenderingServer.frame_post_draw
		var photo := root.get_texture().get_image()
		var file := ProjectSettings.globalize_path("res://../art/review/estudo-%s.jpg"%step[0])
		if photo.save_jpg(file,.97)!=OK:
			quit(1)
			return
	quit()
