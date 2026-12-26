extends Node2D
const TILE = preload("uid://bhk5u1qen4n2o")
const TILE_COLOR = ConnectFourTile.TILE_COLOR #import
@onready var sprite_board: Sprite2D = $board/Sprite2D

const OFFSETS: Array[int] = [-567, -378, -189, 0, 189, 378, 567]
# NOTE: x is equivalent to the gap between holes, and 4x = 1 hole
# NOTE: x = ~37.8

# NOTE: size of board: (1361.0, 1172.0)

var turn_lock: bool = false

# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	new_tile(0, TILE_COLOR.YELLOW)
	new_tile(6, TILE_COLOR.RED)
	print(sprite_board.texture.get_size())
	
# Not built to handle multiple pieces falling at once, but this should never happen anyway
func turn_unlock():
	print("turn unlocked")
	turn_lock = false

func new_tile(column: int, color: TILE_COLOR):
	assert(column >= 0 and column <= 6, "Invalid column: " + str(column))
	var offset := OFFSETS[column]
	var tile: ConnectFourTile = TILE.instantiate()
	add_child(tile)
	tile.set_color(color)
	tile.position = Vector2(offset, -1050)
	turn_lock = true
	tile.on_ground.connect(turn_unlock)
