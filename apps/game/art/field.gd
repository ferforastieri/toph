extends SceneTree

# Same camera, geometry and pose at both resolutions, using the in-game presets.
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
	var view := {"mobs":[],"drops":[],"feedbackTick":0}
	for pos in [Vector2(0,-6),Vector2(-4,-10),Vector2(4,-12),Vector2(0,9)]:
		var id: int = view.mobs.size()+1
		var hp := 100 if id%2 else 160
		view.mobs.append({"id":id,"x":pos.x,"y":pos.y,"hp":hp,"maxHp":hp,"strikeTick":0})
	scene.encounter.sync(view,scene.atlas)
	scene._process(0.)
	for id in scene.encounter.mobs:
		scene.encounter.mobs[id].get_node("Beast").pose(.151,0.,0.)
		scene.encounter.mobs[id].get_node("Caption").hide()
	scene.actors.local.mantle.set_shader_parameter("breeze",0.)
	var study := "estudo" in OS.get_cmdline_user_args()
	await _save("estudo-praca" if study else "praca-combate")
	for id in [2,3,4]:
		scene.encounter.mobs[id].hide()
	scene.actors.local.position = Vector3(-1.21,0,-3.76)
	scene.actors.local.model.rotation.y = 2.65
	scene.actors.local.swing = .88
	scene.actors.local.destination = scene.actors.local.position
	scene.actors.local.advance(0.)
	scene.encounter.mobs[1].rotation.y = -.48
	scene.encounter.mobs[1].get_node("Beast").pose(.3,.61,0.)
	scene.camera.position = Vector3(4.13,1.38,-2.04)
	scene.camera.look_at(Vector3(-.47,1.05,-5.25))
	scene.camera.fov = 34.
	for quality in ["high","low"]:
		var settings := {"resolution":100 if quality=="high" else 75,
			"graphics":quality,"volume":0,"sensitivity":100,"invert":false,"map":false}
		scene._command(["settings",JSON.stringify(settings)])
		await _save(("estudo-" if study else "combate-")+quality)
		if study:
			await _sequence(scene)
			break
	quit()

func _sequence(scene: Node3D) -> void:
	var hero = scene.actors.local
	var wolf = scene.encounter.mobs[1].get_node("Beast")
	# Leave space above the raised sword at the top of the backswing.
	scene.camera.fov = 40.
	scene.camera.look_at(Vector3(-.47,1.27,-5.25))
	var sheet := Image.create_empty(1600,1000,false,Image.FORMAT_RGB8)
	for i in 4:
		var t: float = [0.,.24,.5,1.][i]
		hero.swing = 1.-t
		hero.advance(0.)
		wolf.pose(.3+.4*t,1.-t,0.)
		for frame in 2:
			await RenderingServer.frame_post_draw
		var photo := root.get_texture().get_image()
		photo.convert(Image.FORMAT_RGB8)
		photo.resize(800,500,Image.INTERPOLATE_LANCZOS)
		sheet.blit_rect(photo,Rect2i(0,0,800,500),Vector2i(i%2*800,i/2*500))
	var file := ProjectSettings.globalize_path("res://../art/review/estudo-sequencia.jpg")
	if sheet.save_jpg(file,.97)!=OK:
		quit(1)

func _save(file: String) -> void:
	for frame in 4:
		await RenderingServer.frame_post_draw
	var photo := root.get_texture().get_image()
	var path := ProjectSettings.globalize_path("res://../art/review/"+file+".jpg")
	if photo.save_jpg(path,.97)!=OK:
		quit(1)
