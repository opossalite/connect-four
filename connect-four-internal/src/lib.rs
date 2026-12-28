mod engine;
mod game;

use godot::prelude::*;

struct ConnectFourExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ConnectFourExtension {}

