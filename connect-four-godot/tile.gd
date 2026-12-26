class_name ConnectFourTile
extends CharacterBody2D

signal on_ground

@onready var sprite_2d: Sprite2D = $Sprite2D
@onready var collision_shape_2d: CollisionShape2D = $CollisionShape2D
const CONNECT_FOUR_RED_PIECE := preload("uid://o46h57pfl6up")
const CONNECT_FOUR_YELLOW_PIECE := preload("uid://b7ufxr2dtdj7m")
const GRAVITY_CONSTANT := 8000.0 #px/s
const BOUNCE_CONSTANT := 0.6 #amount of force to preserve
const REST_CONSTANT := 120.0 #amount of velocity under which we don't bounce

enum TILE_COLOR {
	RED,
	YELLOW,
}

var tile_color: TILE_COLOR = TILE_COLOR.RED
#var vertical_velocity: float = 0.0

func _ready() -> void:
	set_color(tile_color)
	
	# enable collision
	var collision_shape := RectangleShape2D.new()
	var texture_size := sprite_2d.texture.get_size()
	collision_shape.size = Vector2(texture_size.x * 0.8, texture_size.y)
	collision_shape_2d.shape = collision_shape

func set_color(color: TILE_COLOR) -> void:
	tile_color = color
	if not is_node_ready():
		return
	if color == TILE_COLOR.RED:
		sprite_2d.texture = CONNECT_FOUR_RED_PIECE
	else:
		sprite_2d.texture = CONNECT_FOUR_YELLOW_PIECE

func _physics_process(delta: float) -> void:
	velocity.y += GRAVITY_CONSTANT * delta
	var collision := move_and_collide(velocity * delta)
	if collision and velocity.y > 0:
		if velocity.y < REST_CONSTANT:
			velocity.y = 0.0
			print("stopped")
			on_ground.emit()
			set_physics_process(false) #movement complete, but still acts as a collision body
		else:
			velocity = velocity.bounce(collision.get_normal()) * BOUNCE_CONSTANT
	
