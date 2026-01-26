

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Grid {
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Vec<char>>,
}

pub struct Piece {
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Vec<char>>,
}

pub fn solve(player: i32, grid: &Grid, piece: &Piece) -> Point {
    let my_chars = if player == 1 { vec!['a', '@'] } else { vec!['s', '$'] };
    // let opp_chars = if player == 1 { vec!['s', '$'] } else { vec!['a', '@'] };
    
    let mut valid_moves = Vec::new();
    
    // Bounds for piece top-left
    // x from -piece.width + 1 to grid.width - 1
    // y from -piece.height + 1 to grid.height - 1
    // Actually, purely strictly:
    // If piece has a '#' at (px, py), then grid(x+px, y+py) must be valid.
    
    for y in (-piece.height + 1)..grid.height {
        for x in (-piece.width + 1)..grid.width {
            if is_valid(x, y, grid, piece, &my_chars) {
                valid_moves.push(Point { x, y });
            }
        }
    }
    
    if valid_moves.is_empty() {
        return Point { x: 0, y: 0 };
    }
    
    // Heuristic: Maximize distance from center? Or connect to opponent?
    // Let's implement a simple "Closest to center" or "First valid" for now to test basic mechanics.
    // Or closer to opponents.
    
    // Opponent positions
    let mut opp_points = Vec::new();
    let opp_chars = if player == 1 { vec!['s', '$'] } else { vec!['a', '@'] };
    for r in 0..grid.height {
        for c in 0..grid.width {
            if opp_chars.contains(&grid.cells[r as usize][c as usize]) {
                opp_points.push(Point { x: c, y: r });
            }
        }
    }

    // Default target: center
    let center = Point { x: grid.width / 2, y: grid.height / 2 };
    
    let mut best_move = valid_moves[0];
    let mut min_dist = f64::MAX;

    for m in &valid_moves {
        let mut dist = f64::MAX;
        
        if opp_points.is_empty() {
            dist = distance(m.x, m.y, center.x, center.y);
        } else {
            // Find minimum distance from any part of the placed piece to any opponent cell
            for py in 0..piece.height {
                for px in 0..piece.width {
                    if piece.cells[py as usize][px as usize] != '.' {
                         let abs_x = m.x + px;
                         let abs_y = m.y + py;
                         
                         for opp in &opp_points {
                             let d = distance(abs_x, abs_y, opp.x, opp.y);
                             if d < dist {
                                 dist = d;
                             }
                         }
                    }
                }
            }
        }
        
        if dist < min_dist {
            min_dist = dist;
            best_move = *m;
        }
    }

    best_move
}

fn is_valid(x: i32, y: i32, grid: &Grid, piece: &Piece, my_chars: &[char]) -> bool {
    let mut overlap_count = 0;
    
    for py in 0..piece.height {
        for px in 0..piece.width {
            let p_char = piece.cells[py as usize][px as usize];
            if p_char == '.' {
                continue;
            }
            
            let gx = x + px;
            let gy = y + py;
            
            if gx < 0 || gx >= grid.width || gy < 0 || gy >= grid.height {
                return false;
            }
            
            let g_char = grid.cells[gy as usize][gx as usize];
            if my_chars.contains(&g_char) {
                overlap_count += 1;
            } else if g_char != '.' {
                // Opponent or obstacle
                return false;
            }
        }
    }
    
    overlap_count == 1
}

fn distance(x1: i32, y1: i32, x2: i32, y2: i32) -> f64 {
    (((x1 - x2).pow(2) + (y1 - y2).pow(2)) as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(distance(0, 0, 3, 4), 5.0);
    }

    #[test]
    fn test_is_valid_simple() {
        // 3x3 grid
        let cells = vec![
            vec!['.', '.', '.'],
            vec!['.', 'a', '.'],
            vec!['.', '.', '.'],
        ];
        let grid = Grid { width: 3, height: 3, cells };
        
        // Piece 1x1
        let p_cells = vec![vec!['O']];
        let piece = Piece { width: 1, height: 1, cells: p_cells };
        
        let my_chars = vec!['a', '@'];
        
        // Place on top of 'a' -> Overlap 1. Valid?
        // piece 'O' overlaps 'a'.
        // logic: if my_chars contains grid_char -> overlap++
        // So yes, (1, 1) should be valid if it's the only overlap.
        assert!(is_valid(1, 1, &grid, &piece, &my_chars));
        
        // Place empty space (0,0) -> Overlap 0. Invalid.
        assert!(!is_valid(0, 0, &grid, &piece, &my_chars));
    }
}
