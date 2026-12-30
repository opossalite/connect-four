extends Node2D
@onready var collision_shape_2d: CollisionShape2D = $Area2D/CollisionShape2D
@onready var sprite_2d: Sprite2D = $Sprite2D
@onready var area_2d: Area2D = $Area2D
const ARROW = preload("uid://c1vd5j0o2hcak")
const ARROW_SELECTED = preload("uid://dick2k8to17d4")


# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	var collision_shape := RectangleShape2D.new()
	var texture_size := sprite_2d.texture.get_size()
	collision_shape.size = Vector2(texture_size.x, texture_size.y)
	collision_shape_2d.shape = collision_shape
	
	
	area_2d.mouse_entered.connect(mouse_entered)
	area_2d.mouse_exited.connect(mouse_exited)
	area_2d.input_event.connect(mouse_clicked)


func mouse_entered() -> void:
	sprite_2d.texture = ARROW_SELECTED

func mouse_exited() -> void:
	sprite_2d.texture = ARROW

func mouse_clicked(_viewport: Node, event: InputEvent, _shape_idx: int) -> void:
	if not (event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT):
		return
	get_tree().change_scene_to_file("res://menu.tscn")
