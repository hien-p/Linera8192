use async_graphql::{Request, Response};
use linera_sdk::linera_base_types::{ContractAbi, ServiceAbi};

pub struct Linera8192Abi;

impl ContractAbi for Linera8192Abi {
    type Operation = crate::ops::Operation;
    type Response = crate::ops::OperationResponse;
}

impl ServiceAbi for Linera8192Abi {
    type Query = Request;
    type QueryResponse = Response;
}

pub mod board;
pub mod state;
pub mod ops {
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Copy, Debug, Serialize, Deserialize)]
    pub enum Direction {
        Up,
        Down,
        Left,
        Right,
    }

    #[derive(Clone, Debug, Serialize, Deserialize)]
    pub enum Operation {
        NewGame { seed: u64 },
        MakeMove { direction: Direction },
        SubmitToLeaderboard,
    }

    #[derive(Clone, Debug, Serialize, Deserialize, Default)]
    pub struct OperationResponse {
        pub board: Vec<u32>,
        pub score: u64,
        pub top_tile: u32,
        pub game_over: bool,
    }
}

pub mod types {
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, Default, Serialize, Deserialize)]
    pub struct Game {
        pub board: Board,
        pub score: u64,
        pub top_tile: u32,
        pub game_over: bool,
    }

    #[derive(Clone, Debug, Default, Serialize, Deserialize)]
    pub struct Board {
        pub tiles: Vec<u32>, // 4x4 stored row-major
    }

    #[derive(Clone, Debug, Serialize, Deserialize, async_graphql::SimpleObject)]
    pub struct GameSummary {
        pub score: u64,
        pub top_tile: u32,
    }
}


