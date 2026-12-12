mod board;
mod cpu;

use board::Game;
use serde::Serialize;
use serde_wasm_bindgen::{from_value, to_value, Serializer};
use wasm_bindgen::prelude::*;

pub use board::{Action, State, View, Wall, WallKind};

fn view_value(game: Game) -> Result<JsValue, JsValue> {
    // A running game has `winner: null`, rather than `undefined`.
    Ok(game
        .view()
        .serialize(&Serializer::new().serialize_missing_as_null(true))?)
}

fn read_game(state: JsValue) -> Result<Game, JsValue> {
    Game::try_from(from_value::<State>(state)?).map_err(JsValue::from_str)
}

#[wasm_bindgen]
pub fn initial_state() -> JsValue {
    view_value(Game::initial()).expect("the initial view is serializable")
}

#[wasm_bindgen]
pub fn play_action(state: JsValue, action: JsValue) -> Result<JsValue, JsValue> {
    let game = read_game(state)?;
    let action = from_value::<Action>(action)?;
    view_value(game.play(action).map_err(JsValue::from_str)?)
}

#[wasm_bindgen]
pub fn cpu_action(state: JsValue) -> Result<JsValue, JsValue> {
    let game = read_game(state)?;
    let action = cpu::choose(game.position).ok_or_else(|| JsValue::from_str("No legal action."))?;
    Ok(to_value(&action)?)
}

#[cfg(test)]
mod tests;
