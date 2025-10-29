use linera_sdk::views::{linera_views, MapView, RegisterView, RootView, ViewStorageContext};

use crate::types::{Game, GameSummary};

#[derive(RootView)]
#[view(context = ViewStorageContext)]
pub struct AppState {
    pub current_game: RegisterView<Game>,
    // Key is a composite (neg_top_tile, neg_score, insertion_counter) serialized as bytes
    pub leaderboard: MapView<Vec<u8>, GameSummary>,
    pub insertion_counter: RegisterView<u64>,
}

impl AppState {
    pub fn make_leaderboard_key(top_tile: u32, score: u64, ordinal: u64) -> Vec<u8> {
        // Sort descending by top_tile then score, ascending by ordinal for tie-breaker
        let neg_top = u32::MAX - top_tile;
        let neg_score = u64::MAX - score;
        let mut key = Vec::with_capacity(4 + 8 + 8);
        key.extend_from_slice(&neg_top.to_be_bytes());
        key.extend_from_slice(&neg_score.to_be_bytes());
        key.extend_from_slice(&ordinal.to_be_bytes());
        key
    }
}


