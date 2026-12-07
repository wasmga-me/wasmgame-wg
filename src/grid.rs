//! Grid utilities for Flash-style puzzle, maze, territory, and tower-defense games:
//! 4-connected BFS flow fields, flood-fill region capture, and hex-grid neighbors.

/// 4-connected BFS flow-field distance solver.
///
/// Writes `0` at every unblocked cell in `goals`, shortest 4-connected step
/// distances for reachable unblocked cells, and `-1` for blocked or unreachable
/// cells into `dist_out` (must have length `>= cols * rows`).
/// Returns the number of reachable cells.
pub fn bfs_flow(
    cols: usize,
    rows: usize,
    blocked: impl Fn(usize, usize) -> bool,
    goals: &[(usize, usize)],
    dist_out: &mut [i32],
) -> usize {
    let n = cols.saturating_mul(rows);
    if n == 0 || dist_out.len() < n {
        return 0;
    }
    dist_out[..n].fill(-1);
    let mut queue = Vec::with_capacity(n.min(256));
    for &(gx, gy) in goals {
        if gx < cols && gy < rows && !blocked(gx, gy) {
            let idx = gy * cols + gx;
            if dist_out[idx] == -1 {
                dist_out[idx] = 0;
                queue.push((gx, gy));
            }
        }
    }
    let mut head = 0usize;
    while head < queue.len() {
        let (x, y) = queue[head];
        head += 1;
        let next_d = dist_out[y * cols + x] + 1;
        let nbrs = [(x, y.wrapping_sub(1)), (x + 1, y), (x, y + 1), (x.wrapping_sub(1), y)];
        for (nx, ny) in nbrs {
            if nx < cols && ny < rows {
                let nidx = ny * cols + nx;
                if dist_out[nidx] == -1 && !blocked(nx, ny) {
                    dist_out[nidx] = next_d;
                    queue.push((nx, ny));
                }
            }
        }
    }
    queue.len()
}

/// Returns the 4-connected neighbor `(nx, ny)` with strictly smaller non-negative
/// distance in `dist` (computed by [`bfs_flow`]), or `None` at a goal or unreachable cell.
pub fn flow_step(cols: usize, rows: usize, dist: &[i32], x: usize, y: usize) -> Option<(usize, usize)> {
    let n = cols.saturating_mul(rows);
    if n == 0 || dist.len() < n || x >= cols || y >= rows {
        return None;
    }
    let cur = dist[y * cols + x];
    if cur <= 0 {
        return None;
    }
    let mut best_d = cur;
    let mut best: Option<(usize, usize)> = None;
    let nbrs = [(x, y.wrapping_sub(1)), (x + 1, y), (x, y + 1), (x.wrapping_sub(1), y)];
    for (nx, ny) in nbrs {
        if nx < cols && ny < rows {
            let d = dist[ny * cols + nx];
            if d >= 0 && d < best_d {
                best_d = d;
                best = Some((nx, ny));
            }
        }
    }
    best
}

/// 4-connected flood-fill from `seeds` through cells where `passable(x, y)` is true.
///
/// Writes `1` for reached passable cells and `0` elsewhere into `visited_out`
/// (must have length `>= cols * rows`). Returns the number of reached cells.
pub fn flood_region(
    cols: usize,
    rows: usize,
    seeds: &[(usize, usize)],
    passable: impl Fn(usize, usize) -> bool,
    visited_out: &mut [u8],
) -> usize {
    let n = cols.saturating_mul(rows);
    if n == 0 || visited_out.len() < n {
        return 0;
    }
    visited_out[..n].fill(0);
    let mut stack = Vec::with_capacity(n.min(256));
    let mut count = 0usize;
    for &(sx, sy) in seeds {
        if sx < cols && sy < rows {
            let idx = sy * cols + sx;
            if visited_out[idx] == 0 && passable(sx, sy) {
                visited_out[idx] = 1;
                stack.push((sx, sy));
                count += 1;
            }
        }
    }
    while let Some((x, y)) = stack.pop() {
        let nbrs = [(x, y.wrapping_sub(1)), (x + 1, y), (x, y + 1), (x.wrapping_sub(1), y)];
        for (nx, ny) in nbrs {
            if nx < cols && ny < rows {
                let nidx = ny * cols + nx;
                if visited_out[nidx] == 0 && passable(nx, ny) {
                    visited_out[nidx] = 1;
                    stack.push((nx, ny));
                    count += 1;
                }
            }
        }
    }
    count
}

/// Returns the 6 neighbor `(col, row)` coordinates in an offset-row hexagonal grid.
///
/// When `odd_row_right` is `true`, odd rows (`row & 1 != 0`) are shifted right by
/// half a cell (standard odd-r offset). When `false`, even rows are shifted right.
pub fn hex_neighbors(col: i32, row: i32, odd_row_right: bool) -> [(i32, i32); 6] {
    let shift_right = (row & 1 != 0) == odd_row_right;
    if shift_right {
        [(col + 1, row), (col, row + 1), (col + 1, row + 1), (col - 1, row), (col, row - 1), (col + 1, row - 1)]
    } else {
        [(col + 1, row), (col - 1, row + 1), (col, row + 1), (col - 1, row), (col - 1, row - 1), (col, row - 1)]
    }
}
