class_name Menu
extends Node2D
const GAME = preload("uid://kkvw1qoqvfk3")
const TRAINING_PAGE = preload("uid://cmkufyc3el4xg")
@onready var pv_e: Button = $PvE


# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	pass # Replace with function body.

# Called every frame. 'delta' is the elapsed time since the previous frame.
func _process(delta: float) -> void:
	pass

func _on_pv_p_pressed() -> void:
	var game: Game = GAME.instantiate()
	game.game_type = Game.GameType.PvP
	get_tree().change_scene_to_node(game)

func _on_pv_e_pressed() -> void:
	var game: Game = GAME.instantiate()
	game.game_type = Game.GameType.PvE
	get_tree().change_scene_to_node(game)

func _on_ev_e_pressed() -> void:
	var training_page: TrainingPage = TRAINING_PAGE.instantiate()
	#game.game_type = Game.GameType.PvE
	get_tree().change_scene_to_node(training_page)
