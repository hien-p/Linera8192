use crate::ops::Direction;

pub struct MoveOutcome {
    pub tiles: Vec<u32>,
    pub score_delta: u64,
    pub merged: bool,
}

pub fn apply_move(mut tiles: Vec<u32>, direction: Direction) -> MoveOutcome {
    debug_assert_eq!(tiles.len(), 16);
    let mut score_delta: u64 = 0;
    let mut any_change = false;

    match direction {
        Direction::Left | Direction::Right => {
            for r in 0..4 {
                let mut row: Vec<u32> = (0..4).map(|c| tiles[r * 4 + c]).collect();
                if matches!(direction, Direction::Right) {
                    row.reverse();
                }
                let (new_row, gained, changed) = compress_and_merge(row);
                score_delta += gained as u64;
                any_change |= changed;
                let mut out_row = new_row;
                if matches!(direction, Direction::Right) {
                    out_row.reverse();
                }
                for c in 0..4 {
                    tiles[r * 4 + c] = out_row[c];
                }
            }
        }
        Direction::Up | Direction::Down => {
            for c in 0..4 {
                let mut col: Vec<u32> = (0..4).map(|r| tiles[r * 4 + c]).collect();
                if matches!(direction, Direction::Down) {
                    col.reverse();
                }
                let (new_col, gained, changed) = compress_and_merge(col);
                score_delta += gained as u64;
                any_change |= changed;
                let mut out_col = new_col;
                if matches!(direction, Direction::Down) {
                    out_col.reverse();
                }
                for r in 0..4 {
                    tiles[r * 4 + c] = out_col[r];
                }
            }
        }
    }

    if any_change {
        spawn_tile_deterministic(&mut tiles);
    }

    MoveOutcome { tiles, score_delta, merged: any_change }
}

fn compress_and_merge(line: Vec<u32>) -> (Vec<u32>, u32, bool) {
    // Remove zeros
    let filtered: Vec<u32> = line.into_iter().filter(|&v| v != 0).collect();
    let original_len = filtered.len();
    let mut gained: u32 = 0;
    let mut i = 0;
    let mut out: Vec<u32> = Vec::with_capacity(4);
    while i < filtered.len() {
        if i + 1 < filtered.len() && filtered[i] == filtered[i + 1] {
            let merged = filtered[i] * 2;
            out.push(merged);
            gained += merged;
            i += 2;
        } else {
            out.push(filtered[i]);
            i += 1;
        }
    }
    while out.len() < 4 { out.push(0); }
    // Determine if changed: either compaction changed order/zeros or a merge occurred
    let changed = out.iter().filter(|&&v| v != 0).count() != original_len
        || out.windows(2).any(|w| w[0] == 0 && w[1] != 0)
        || gained > 0;
    (out, gained, changed)
}

fn spawn_tile_deterministic(tiles: &mut [u32]) {
    // Deterministic simple spawn: first zero becomes 2; if none, do nothing.
    if let Some(pos) = tiles.iter().position(|&v| v == 0) {
        tiles[pos] = 2;
    }
}

pub fn top_tile(tiles: &[u32]) -> u32 { tiles.iter().copied().max().unwrap_or(0) }

pub fn has_moves(tiles: &[u32]) -> bool {
    if tiles.iter().any(|&v| v == 0) { return true; }
    // Check adjacent equal tiles
    for r in 0..4 {
        for c in 0..4 {
            let v = tiles[r * 4 + c];
            if c + 1 < 4 && v == tiles[r * 4 + (c + 1)] { return true; }
            if r + 1 < 4 && v == tiles[(r + 1) * 4 + c] { return true; }
        }
    }
    false
}


