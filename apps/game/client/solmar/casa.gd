@tool
extends Node3D

## Peças da Oficina usam coordenadas locais: fachada voltada para +Z.
const TELHADOS = {
	"jade": preload("res://solmar/telhado_jade.glb"),
	"cobre": preload("res://solmar/telhado_cobre.glb"),
	"anil": preload("res://solmar/telhado_anil.glb"),
	"mel": preload("res://solmar/telhado_mel.glb"),
}
const FACHADAS = {
	"mare": [preload("res://solmar/mare.glb"), 6.25, preload("res://solmar/longe_mare.glb")],
	"coral": [preload("res://solmar/coral.glb"), 6.7, preload("res://solmar/longe_coral.glb")],
	"noite": [preload("res://solmar/noite.glb"), 6.1, preload("res://solmar/longe_noite.glb")],
	"mel": [preload("res://solmar/mel.glb"), 6.45, preload("res://solmar/longe_mel.glb")],
}
const TOLDOS = {
	"jade": preload("res://solmar/toldo_jade.glb"),
	"cobre": preload("res://solmar/toldo_cobre.glb"),
}

@export_enum("mare", "coral", "noite", "mel") var fachada := "mare":
	set(value):
		fachada = value
		_atualizar()
@export_enum("jade", "cobre", "anil", "mel") var telhado := "jade":
	set(value):
		telhado = value
		_atualizar()
@export_enum("jade", "cobre", "sem") var toldo := "jade":
	set(value):
		toldo = value
		_atualizar()
@export var sacada := true:
	set(value):
		sacada = value
		_atualizar()
@export var chamine_direita := false:
	set(value):
		chamine_direita = value
		_atualizar()

var _pecas: Array[Node3D] = []

func _atualizar() -> void:
	if is_node_ready():
		_montar()

func _ready() -> void:
	_montar()

func _montar() -> void:
	for peca in _pecas:
		remove_child(peca)
		peca.queue_free()
	_pecas.clear()
	var base: Array = FACHADAS[fachada]
	var altura: float = base[1]
	var perto := _encaixar(base[0], Vector3.ZERO)
	var longe := _encaixar(base[2], Vector3.ZERO)
	# Uma única decisão de visibilidade evita buracos ou sobreposição na troca.
	var externa: MeshInstance3D = longe.find_children("*", "MeshInstance3D", true, false)[0]
	externa.visibility_range_begin = 48
	externa.visibility_range_begin_margin = 3
	for mesh in perto.find_children("*", "MeshInstance3D", true, false):
		mesh.visibility_parent = mesh.get_path_to(externa)
	_encaixar(TELHADOS[telhado], Vector3.UP * altura)
	var x := 2.0 if chamine_direita else -2.0
	_encaixar(preload("res://solmar/chamine.glb"), Vector3(x, altura, -1.5))
	_encaixar(preload("res://solmar/portal.glb"), Vector3(0, .02, 3.62), 35)
	if sacada:
		_encaixar(preload("res://solmar/sacada.glb"), Vector3(0, 3.45, 3.59), 55)
	if TOLDOS.has(toldo):
		for lado in [-1, 1]:
			_encaixar(TOLDOS[toldo], Vector3(lado * 2.64, 2.42, 3.62))

func _encaixar(scene: PackedScene, at: Vector3, distance := 0.0) -> Node3D:
	var piece: Node3D = scene.instantiate()
	piece.position = at
	add_child(piece)
	_pecas.append(piece)
	if distance > 0:
		for mesh in piece.find_children("*", "MeshInstance3D", true, false):
			mesh.visibility_range_end = distance
			mesh.visibility_range_end_margin = 3
	return piece
