#![cfg_attr(target_arch = "wasm32", no_main)]

use linera_sdk::{
    linera_base_types::WithContractAbi,
    views::{RootView, View},
    Contract, ContractRuntime,
};

use linera_8192::{
    board::{apply_move, has_moves, top_tile},
    ops::Operation,
    ops::OperationResponse,
    state::AppState,
    types::{Game, GameSummary},
    Linera8192Abi,
};

linera_sdk::contract!(AppContract);

pub struct AppContract {
    state: AppState,
    runtime: ContractRuntime<Self>,
}

impl WithContractAbi for AppContract {
    type Abi = Linera8192Abi;
}

impl Contract for AppContract {
    type Message = ();
    type InstantiationArgument = Option<u64>; // optional seed
    type Parameters = ();
    type EventValue = ();

    async fn load(runtime: ContractRuntime<Self>) -> Self {
        let state = AppState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        AppContract { state, runtime }
    }

    async fn instantiate(&mut self, seed: Option<u64>) {
        if self.state.insertion_counter.get() == &0 {
            self.state.insertion_counter.set(1);
        }
        if seed.is_some() || self.state.current_game.get().board.tiles.is_empty() {
            let mut game = Game::default();
            game.board.tiles = vec![0; 16];
            // Seed two tiles for a new game placeholder
            game.board.tiles[0] = 2;
            game.board.tiles[1] = 2;
            game.top_tile = 2;
            self.state.current_game.set(game);
        }
    }

    async fn execute_operation(&mut self, operation: Operation) -> OperationResponse {
        match operation {
            Operation::NewGame { .. } => {
                let mut game = Game::default();
                game.board.tiles = vec![0; 16];
                game.board.tiles[0] = 2;
                game.board.tiles[1] = 2;
                game.top_tile = 2;
                self.state.current_game.set(game);
            }
            Operation::MakeMove { direction } => {
                let mut game = self.state.current_game.get().clone();
                let outcome = apply_move(game.board.tiles.clone(), direction);
                if outcome.merged {
                    game.board.tiles = outcome.tiles;
                    game.score = game.score.saturating_add(outcome.score_delta);
                    game.top_tile = top_tile(&game.board.tiles);
                    game.game_over = !has_moves(&game.board.tiles);
                    self.state.current_game.set(game);
                }
            }
            Operation::SubmitToLeaderboard => {
                let game = self.state.current_game.get().clone();
                let ordinal = *self.state.insertion_counter.get();
                let key = AppState::make_leaderboard_key(game.top_tile, game.score, ordinal);
                self.state
                    .leaderboard
                    .insert(&key, GameSummary { score: game.score, top_tile: game.top_tile })
                    .expect("Failed to insert into leaderboard");
                self.state.insertion_counter.set(ordinal + 1);
            }
        }

        let g = self.state.current_game.get();
        OperationResponse {
            board: g.board.tiles.clone(),
            score: g.score,
            top_tile: g.top_tile,
            game_over: g.game_over,
        }
    }

    async fn execute_message(&mut self, _message: ()) {}

    async fn store(mut self) {
        self.state.save().await.expect("Failed to save state");
    }
}


