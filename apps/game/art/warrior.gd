extends SceneTree

func _initialize() -> void:
	_capture.call_deferred()

func _capture() -> void:
	var scene = preload("res://main.tscn").instantiate()
	root.add_child(scene)
	scene.set_process(false)
	scene.chart.hide()
	scene.actors.local.free()
	scene.actors.clear()
	scene._players([{"characterId":"local","x":0,"y":0,"archetype":"warrior"}])
	scene._process(0.)
	var actor = scene.actors.local
	actor.mantle.set_shader_parameter("breeze",0.)
	var camera: Camera3D = scene.camera
	var args := OS.get_cmdline_user_args()
	if args.size()==2 and args[0]=="sequencia":
		await _sequence(actor,camera,args[1])
		return
	var views := [
		["praca",camera.position,camera.position-camera.global_basis.z,camera.fov],
		["rosto",Vector3(-.31,1.735,-1.33),Vector3(.075,1.665,0),30.],
		["corpo",Vector3(-1.11,1.32,-4.91),Vector3(.15,.97,-.12),26.],
		["costas",Vector3(-2.71,1.38,4.65),Vector3(.11,1.01,0),25.],
		["golpe",Vector3(-6.6,1.4,-2.6),Vector3(0,.91,-.81),26.],
		["corrida",Vector3(-3.52,1.33,-4.05),Vector3(0,1.05,0),28.]
	]
	for view in views:
		if args.size() and view[0] not in args:
			continue
		if view[0]=="golpe":
			actor.swing = .46
			actor.advance(0.)
		if view[0]=="corrida":
			actor.swing = 0.
			for i in 14:
				actor.destination = actor.position + Vector3.FORWARD
				actor.advance(1./30.)
			actor.position = Vector3.ZERO
		camera.position = view[1]
		camera.look_at(view[2])
		camera.fov = view[3]
		for frame in 3:
			await RenderingServer.frame_post_draw
		var photo := root.get_texture().get_image()
		var file := ProjectSettings.globalize_path("res://../art/review/guerreiro-%s.jpg"%view[0])
		if photo.save_jpg(file,.97)!=OK:
			quit(1)
			return
	quit()

func _sequence(actor: Node3D, camera: Camera3D, folder: String) -> void:
	camera.position = Vector3(-5.55,1.56,-3.92)
	camera.look_at(Vector3(0,1.25,-.6))
	camera.fov = 24.
	for frame in 3:
		await RenderingServer.frame_post_draw
	for i in 24:
		if i == 3:
			actor.target({"x":0,"y":0,"actionTick":1})
		actor.advance(1./36.)
		await RenderingServer.frame_post_draw
		var photo := root.get_texture().get_image()
		if photo.save_png(folder.path_join("%02d.png"%i))!=OK:
			quit(1)
			return
	quit()
