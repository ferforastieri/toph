extends SceneTree

func _initialize() -> void:
	_capture.call_deferred()

func _capture() -> void:
	var scene = preload("res://main.tscn").instantiate()
	root.add_child(scene)
	if "aereo" in OS.get_cmdline_user_args():
		await _overview(scene)
		return
	var shots := {}
	for town in scene.atlas.towns.values():
		if town.id == "solmar":
			continue
		var target: Vector2 = town.lots[0].offset
		var angle := atan2(-target.x,-target.y)
		shots[town.id] = [town.center+Vector2(0,3),angle*.56,-.048,15.]
	shots.serena = [scene.atlas.towns.serena.center+Vector2(0,-34),.03,-.29,19.]
	shots.aurora = [scene.atlas.towns.aurora.center+Vector2(3,0),.57,.06,12.]
	shots.nivalis = [scene.atlas.towns.nivalis.center+Vector2(-3,30),-.24,-.052,14.]
	shots.astralis = [scene.atlas.towns.astralis.center+Vector2(0,8),0.,-.055,24.]
	shots.valdoria = [scene.atlas.towns.valdoria.center+Vector2(-2,-10),-.75,-.06,14.]
	shots.kharun = [scene.atlas.towns.kharun.center+Vector2(0,1),.28,.06,12.]
	shots.palmara = [scene.atlas.towns.palmara.center+Vector2(-5,15),.06,-.12,14.]
	shots.faeloria = [scene.atlas.towns.faeloria.center+Vector2(0,-3),.06,-.206,16.]
	shots.feralia = [scene.atlas.towns.feralia.center+Vector2(-4,5),-2.42,.05,10.]
	shots.marea = [scene.atlas.towns.marea.center+Vector2(-22,3),-1.42,-.04,11.]
	shots.sapientia = [scene.atlas.towns.sapientia.center+Vector2(2,-5),.27,-.16,13.]
	shots.corsaria = [scene.atlas.towns.corsaria.center+Vector2(0,14),-2.54,.13,13.]
	shots.ponte = [Vector2(0,54),PI,.145,13.]
	shots.estrada = [Vector2(0,208),PI,.16,17.]
	shots.mapa = [Vector2.ZERO,0.,.075,12.]
	var hero = scene.actors.local
	for key in shots:
		if OS.get_cmdline_user_args().size() and key not in OS.get_cmdline_user_args():
			continue
		var shot: Array = shots[key]
		hero.position = Vector3(shot[0].x,0,shot[0].y)
		hero.destination = hero.position
		hero.model.rotation.y = PI + shot[1]
		scene.yaw = shot[1]
		scene.pitch = shot[2]
		scene.zoom = shot[3]
		scene.chart.expanded = key == "mapa"
		for frame in 3:
			await RenderingServer.frame_post_draw
		var output := ProjectSettings.globalize_path("res://../art/review/%s.jpg" % key)
		var result := root.get_texture().get_image().save_jpg(output,.95)
		if result != OK:
			quit(result)
			return
		print("Captured ",key)
	quit()

func _overview(scene: Node3D) -> void:
	var hero = scene.actors.local
	scene.set_process(false)
	scene.chart.hide()
	var camera: Camera3D = scene.camera
	camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	var board := Image.create(1920,1080,false,Image.FORMAT_RGB8)
	var index := 0
	for id in ["umbra","nivalis","serena","faeloria","astralis","valdoria","aurora","solmar",
			"sapientia","ignis","feralia","corsaria","marea","palmara","kharun"]:
		var town: Dictionary = scene.atlas.towns[id]
		var center: Vector2 = town.bounds.get_center()
		hero.position = Vector3(center.x,0,center.y)
		scene.atlas.follow(center)
		camera.size = maxf(211.,town.bounds.size.y*1.08)
		camera.position = hero.position+Vector3(0,245,128)
		camera.look_at(hero.position)
		scene.city.env.fog_density *= .13
		scene.city.env.ambient_light_energy = .95
		for frame in 2:
			await RenderingServer.frame_post_draw
		var shot := root.get_texture().get_image()
		shot.convert(Image.FORMAT_RGB8)
		shot.resize(576,360,Image.INTERPOLATE_LANCZOS)
		board.blit_rect(shot,Rect2i(96,0,384,360),Vector2i(index%5,index/5)*Vector2i(384,360))
		index += 1
	quit(board.save_jpg(ProjectSettings.globalize_path("res://../art/review/aereo.jpg"),.95))
