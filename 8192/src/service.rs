#![cfg_attr(target_arch = "wasm32", no_main)]

use std::sync::Arc;

use async_graphql::{EmptySubscription, Object, Request, Response, Schema};
use linera_sdk::{linera_base_types::WithServiceAbi, views::{View, MapView}, Service, ServiceRuntime};

use linera_8192::{ops::{Direction, Operation}, types::GameSummary, Linera8192Abi, state::AppState};

linera_sdk::service!(AppService);

#[derive(Clone)]
pub struct AppService {
    state: Arc<AppState>,
    runtime: Arc<ServiceRuntime<Self>>, 
}

impl WithServiceAbi for AppService {
    type Abi = Linera8192Abi;
}

impl Service for AppService {
    type Parameters = ();

    async fn new(runtime: ServiceRuntime<Self>) -> Self {
        let state = AppState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        AppService { state: Arc::new(state), runtime: Arc::new(runtime) }
    }

    async fn handle_query(&self, request: Request) -> Response {
        let schema = Schema::build(
            self.clone(),
            MutationRoot { runtime: self.runtime.clone() },
            EmptySubscription,
        ).finish();
        schema.execute(request).await
    }
}

#[Object]
impl AppService {
    async fn board(&self) -> Vec<u32> { self.state.current_game.get().board.tiles.clone() }
    async fn score(&self) -> u64 { self.state.current_game.get().score }
    async fn top_tile(&self) -> u32 { self.state.current_game.get().top_tile }
    async fn leaderboard(&self) -> &MapView<Vec<u8>, GameSummary> { &self.state.leaderboard }
}

struct MutationRoot { runtime: Arc<ServiceRuntime<AppService>> }

#[Object]
impl MutationRoot {
    async fn new_game(&self, seed: Option<u64>) -> [u8; 0] {
        self.runtime.schedule_operation(&Operation::NewGame { seed: seed.unwrap_or_default() });
        []
    }

    async fn move_up(&self) -> [u8; 0] { self.enqueue_move(Direction::Up) }
    async fn move_down(&self) -> [u8; 0] { self.enqueue_move(Direction::Down) }
    async fn move_left(&self) -> [u8; 0] { self.enqueue_move(Direction::Left) }
    async fn move_right(&self) -> [u8; 0] { self.enqueue_move(Direction::Right) }

    async fn submit(&self) -> [u8; 0] {
        self.runtime.schedule_operation(&Operation::SubmitToLeaderboard);
        []
    }
}

impl MutationRoot {
    fn enqueue_move(&self, direction: Direction) -> [u8; 0] {
        self.runtime
            .schedule_operation(&Operation::MakeMove { direction });
        []
    }
}


