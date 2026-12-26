extends Node2D

@export var custom_num: int = 24
@onready var label: Label = $Label


# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	label.text = "Hello, World"
	label.modulate = Color.GREEN
	pass # Replace with function body.

func _input(event):
	if event.is_action_pressed("my_action"):
		label.modulate = Color.RED
	
	if event.is_action_released("my_action"):
		label.modulate = Color.GREEN


func _on_label_mouse_entered() -> void:
	label.modulate = Color.DARK_TURQUOISE
	
func _on_label_mouse_exited() -> void:
	label.modulate = Color.GREEN
