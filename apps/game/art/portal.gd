extends SceneTree

# Clean editorial views of the same scenes used by the web client.
func _initialize() -> void:
	_capture.call_deferred()

func _capture() -> void:
	var scene = preload("res://main.tscn").instantiate()
	root.add_child(scene)
	scene.set_process(false)
	scene.chart.hide()
	scene.actors.local.hide()
	scene.city.reduced_motion = true
	var camera: Camera3D = scene.camera
	var output := OS.get_cmdline_user_args()[0]
	for view in [
		["solmar",Vector3(0,4,8),Vector3(0,5,-26),64.],
		["aurora",Vector3(3,5,13),Vector3(-14,6,-22),62.],
		["serena",Vector3(1,14,-17),Vector3(0,19,-68),58.],
		["corsaria",Vector3(-9,6,5),Vector3(11,5,36),66.]
	]:
		var center: Vector2 = scene.atlas.towns[view[0]].center
		scene.atlas.follow(center)
		var origin := Vector3(center.x,0,center.y)
		camera.fov = view[3]
		camera.position = origin+view[1]
		camera.look_at(origin+view[2])
		for frame in 3:
			await RenderingServer.frame_post_draw
		var result := root.get_texture().get_image().save_png(output.path_join(view[0]+".png"))
		if result != OK:
			quit(result)
			return
	quit()
