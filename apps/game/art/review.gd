extends SceneTree

# Use the playable scene and its orbit camera, including camera collisions.
const SHOTS = [
	["praca", 0, 0, 0, .075, 12],
	["orla", -4, -84, .94, .03, 13],
	["feira", -3, -7, .76, .13, 6],
	["casas", 2, -29, -.34, .035, 11],
	["panorama", 0, 8, -.29, .38, 25],
]

func _initialize() -> void:
	_capture.call_deferred()

func _capture() -> void:
	var scene = preload("res://main.tscn").instantiate()
	root.add_child(scene)
	var hero = scene.actors.local
	for shot in SHOTS:
		hero.position = Vector3(shot[1], 0, shot[2])
		hero.destination = hero.position
		hero.model.rotation.y = PI + shot[3]
		scene.yaw = shot[3]
		scene.pitch = shot[4]
		scene.zoom = shot[5]
		for frame in 3:
			await RenderingServer.frame_post_draw
		var output := ProjectSettings.globalize_path("res://../art/review/%s.jpg" % shot[0])
		var result := root.get_texture().get_image().save_jpg(output, .96)
		if result != OK:
			quit(result)
			return
	quit()
