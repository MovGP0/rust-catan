mod action_parser;
mod ansi;
pub mod display;
mod terminal_player;

pub use action_parser::parse_action;

use catan::game::Game;
use catan::player::Randomy;

use terminal_player::TerminalPlayer;

fn main() {
    println!("[START]");

    let mut game = Game::new();
    game.add_player(Box::new(TerminalPlayer::new()));
    game.add_player(Box::new(Randomy::new_player()));
    game.setup_and_play();

    println!("[END]");
}
