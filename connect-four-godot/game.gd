class_name Game
extends Node2D
const TILE = preload("uid://bhk5u1qen4n2o")
const TILE_COLOR = ConnectFourTile.TILE_COLOR #import
@onready var sprite_board: Sprite2D = $board/Sprite2D
@onready var clickable_area_0: Area2D = $selectors/clickable_area0
@onready var clickable_area_1: Area2D = $selectors/clickable_area1
@onready var clickable_area_2: Area2D = $selectors/clickable_area2
@onready var clickable_area_3: Area2D = $selectors/clickable_area3
@onready var clickable_area_4: Area2D = $selectors/clickable_area4
@onready var clickable_area_5: Area2D = $selectors/clickable_area5
@onready var clickable_area_6: Area2D = $selectors/clickable_area6
const CONNECT_FOUR_ARROW = preload("uid://d3on78ehobmhe")
const CONNECT_FOUR_ARROW_SELECTED = preload("uid://bi2pgtvx2rg5u")
@onready var red_win_text: Label = $RedWinText
@onready var yellow_win_text: Label = $YellowWinText
@onready var tie_text: Label = $TieText

enum GameType {
	PvP,
	PvE,
}

enum ConnectFourMessage {
	Ok,
	ColumnFull,
	InvalidColumn,
	RedWin,
	YellowWin,
	Tie,
	WrongTurn,
}

const OFFSETS: Array[int] = [-567, -378, -189, 0, 189, 378, 567]
# NOTE: x is equivalent to the gap between holes, and 4x = 1 hole
# NOTE: distance between each tile: 189
# NOTE: x = ~37.8
# NOTE: size of board: (1361.0, 1172.0)

var turn_lock: bool = false
var animation_running: bool = false
var turn: TILE_COLOR = TILE_COLOR.RED #actually randomized internally
var clickable_areas: Array[Area2D]
var game_type: GameType
var engine: GamePVP

# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	clickable_areas = [
		$selectors/clickable_area0,
		$selectors/clickable_area1,
		$selectors/clickable_area2,
		$selectors/clickable_area3,
		$selectors/clickable_area4,
		$selectors/clickable_area5,
		$selectors/clickable_area6,
	]
	for i in clickable_areas.size():
		var area := clickable_areas[i]
		area.mouse_entered.connect(entered_area.bind(i))
		area.mouse_exited.connect(exited_area.bind(i))
		area.input_event.connect(clicked_area.bind(i))
	engine = GamePVP.create()
	turn = engine.whose_turn() as TILE_COLOR

###
### SIGNALS
###


# Not built to handle multiple pieces falling at once, but this should never happen anyway
func animation_complete():
	turn = TILE_COLOR.YELLOW if turn == TILE_COLOR.RED else TILE_COLOR.RED
	if game_type == GameType.PvP:
		turn_lock = false
		release_lock_visuals()
	else:
		# call the ai if it's their turn, otherwise switch back to the player
		pass

func entered_area(i: int):
	if turn_lock == false and not engine.is_column_full(i) and not engine.is_game_over():
		clickable_areas[i].get_child(1).texture = CONNECT_FOUR_ARROW_SELECTED

func exited_area(i: int):
	if turn_lock == false:
		clickable_areas[i].get_child(1).texture = CONNECT_FOUR_ARROW

func clicked_area(_viewport: Node, event: InputEvent, _shape_idx: int, i: int):
	if turn_lock == false and event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT and not engine.is_column_full(i) and not engine.is_game_over():
		new_tile(i, turn)

###
### FUNCTIONS
###

func lock_visuals():
	for i in 7:
		clickable_areas[i].get_child(1).texture = CONNECT_FOUR_ARROW

func release_lock_visuals():
	var query := PhysicsPointQueryParameters2D.new()
	query.position = get_global_mouse_position()
	query.collide_with_areas = true
	query.collide_with_bodies = false

	for area in get_world_2d().direct_space_state.intersect_point(query):
		if area.collider in clickable_areas and not engine.is_game_over():
			var i := clickable_areas.find(area.collider) #get index so we can see if column is full now
			if not engine.is_column_full(i):
				area.collider.get_child(1).texture = CONNECT_FOUR_ARROW_SELECTED

func new_tile(column: int, color: TILE_COLOR) -> ConnectFourMessage:
	var result := engine.place(column, color) as ConnectFourMessage
	match result:
		ConnectFourMessage.Ok:
			# piece was placed correctly, continue as normal
			pass
		ConnectFourMessage.ColumnFull:
			# must choose another spot
			print("ERROR: Column full!")
			return result
		ConnectFourMessage.InvalidColumn:
			# must choose another spot
			print("ERROR: Column invalid!")
			return result
		ConnectFourMessage.RedWin:
			# game ends
			red_win_text.visible = true
			pass
		ConnectFourMessage.YellowWin:
			# game ends
			yellow_win_text.visible = true
			pass
		ConnectFourMessage.Tie:
			# game ends
			tie_text.visible = true
			pass
		ConnectFourMessage.WrongTurn:
			# we fucked up
			print("we fucked up")
			print("switching the turn")
			turn = TILE_COLOR.RED if turn == TILE_COLOR.YELLOW else TILE_COLOR.YELLOW
			return result
	
	var offset := OFFSETS[column]
	var tile: ConnectFourTile = TILE.instantiate()
	add_child(tile)
	tile.set_color(color)
	tile.position = Vector2(offset, -1050)
	turn_lock = true
	lock_visuals()
	tile.on_ground.connect(animation_complete)
	
	return ConnectFourMessage.Ok
