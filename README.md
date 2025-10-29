# Linera 8192 Game Contract

A 2048-style sliding puzzle game built on the Linera blockchain. Players slide numbered tiles on a 4x4 grid to combine them and create tiles with higher numbers, with the goal of reaching the 8192 tile.

## Architecture

### Contract (`src/contract.rs`)
Handles blockchain operations and game logic:
- **NewGame**: Initializes a fresh 4x4 game board with two random tiles
- **MakeMove**: Processes player moves (up, down, left, right) and updates game state
- **SubmitToLeaderboard**: Records completed games to the global leaderboard

### Service (`src/service.rs`)
Provides GraphQL API for frontend interaction:
- **Queries**:
  - `board`: Get current game board state
  - `score`: Get current game score
  - `topTile`: Get highest numbered tile on board
  - `leaderboard(limit)`: Get top players by score
- **Mutations**:
  - `newGame(seed?)`: Start a new game with optional seed
  - `moveUp/Down/Left/Right`: Execute game moves
  - `submit`: Submit current game to leaderboard

### State (`src/state.rs`)
Manages persistent blockchain storage:
- `current_game`: Current active game state
- `leaderboard`: Global high scores map
- `insertion_counter`: Leaderboard entry counter

### Types (`src/lib.rs`)
Defines the application binary interface (ABI):
- **Operations**: NewGame, MakeMove(Direction), SubmitToLeaderboard
- **Responses**: board, score, top_tile, game_over
- **Data Types**: Game, Board, GameSummary

## Current Status

⚠️ **Development Phase**: Core game mechanics are placeholder implementations
- Game board logic needs to be ported from Sui Move implementation
- Tile merging and random placement algorithms pending
- Score calculation and game over detection incomplete

## Next Steps

1. **Implement Game Logic**:
   - Port board compression/merge algorithms from Sui contract
   - Add random tile placement after each move
   - Implement proper score calculation
   - Add game over detection

2. **Enhance MakeMove**:
   - Connect move operations to actual game state changes
   - Update top_tile, score, and game_over on each move

3. **Optional Improvements**:
   - Split leaderboard into separate application for better isolation
   - Add game replay functionality
   - Implement power-ups or special tiles



## Deployment

### Prerequisites
- Linera CLI installed and configured
- Rust toolchain with `wasm32-unknown-unknown` target
- Active Linera wallet with testnet tokens

### Build the Contract
```bash
# Build for WebAssembly target
cargo build --release --target wasm32-unknown-unknown

# Ensure WASM files are generated
ls target/wasm32-unknown-unknown/release/*.wasm
```

### Deploy to Linera
```bash
# Publish bytecode and create application
linera publish-and-create \
  --json-argument 'null' \
  target/wasm32-unknown-unknown/release/8192_contract.wasm \
  target/wasm32-unknown-unknown/release/8192_service.wasm
```

This command will:
1. Upload the contract and service bytecode to the Linera network
2. Create a new application instance
3. Return the application ID for future reference

### Start the Service
```bash
# Start GraphQL service on port 8080
linera service --port 8080
```

### Access the Application
Once deployed, access your application via GraphiQL at:
```
http://localhost:8080/chains/{CHAIN_ID}/applications/{APPLICATION_ID}
```

Replace `{CHAIN_ID}` and `{APPLICATION_ID}` with the values returned from the deployment command.

### Example GraphQL Queries
```graphql
# Get current game state
query {
  board
  score
  topTile
}

# Start a new game
mutation {
  newGame(seed: "optional-seed")
}

# Make a move
mutation {
  moveRight
}

# Submit to leaderboard
mutation {
  submit
}
```

# Linera8192
