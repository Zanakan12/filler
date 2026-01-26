mod solver;

use std::io::{self, BufRead};
use solver::{Grid, Piece, solve};

fn main() {
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    let mut buffer = String::new();

    // 1. Parse player info
    // Line: $$$ exec p1 : [robots/bender]
    let mut player = 0;
    
    if handle.read_line(&mut buffer).unwrap() > 0 {
        if buffer.contains("exec p1") {
            player = 1;
        } else if buffer.contains("exec p2") {
            player = 2;
        } else {
             eprintln!("Could not determine player from line: {}", buffer);
        }
    }
    
    buffer.clear();

    loop {
        // Read lines until "Anfield"
        // Wait, loop read line.
        let mut w = 0;
        let mut h = 0;
        
        // We need to handle turns.
        // Each turn expect inputs.
        // Simplest way: Loop reading lines looking for keywords.
        
        while handle.read_line(&mut buffer).unwrap() > 0 {
            let line = buffer.trim();
            if line.starts_with("Anfield") {
                // Anfield 20 15:
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    w = parts[1].parse().unwrap_or(0);
                    // parts[2] is like "15:"
                    let h_str = parts[2].trim_end_matches(':');
                    h = h_str.parse().unwrap_or(0);
                }
                
                buffer.clear();
                break; // Proceed to read grid
            }
            buffer.clear();
        }
        
        if w == 0 || h == 0 {
            // Probably EOF
            break;
        }

        // Read Grid
        // First skip header line "000 0123..."
        if handle.read_line(&mut buffer).unwrap() == 0 { break; }
        buffer.clear();
        
        let mut grid_cells = Vec::with_capacity(h as usize);
        for _ in 0..h {
            if handle.read_line(&mut buffer).unwrap() == 0 { break; }
            {
                let line = buffer.trim(); 
                // Line: 000 .................
                // Split by space, second part is the tokens
                // Or just slice from headers length?
                // The numbers are always 4 chars "000 " ?
                // Let's use split_whitespace and take index 1.
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    grid_cells.push(parts[1].chars().collect::<Vec<char>>());
                } else {
                    grid_cells.push(vec!['.'; w as usize]); // fallback
                }
            }
            buffer.clear();
        }
        
        let grid = Grid { width: w, height: h, cells: grid_cells };
        
        // Read Piece
        // "Piece 4 1:"
        let mut pw = 0;
        let mut ph = 0;
        
        if handle.read_line(&mut buffer).unwrap() > 0 {
            let line = buffer.trim();
             if line.starts_with("Piece") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    pw = parts[1].parse().unwrap_or(0);
                    let h_str = parts[2].trim_end_matches(':');
                    ph = h_str.parse().unwrap_or(0);
                }
             }
        }
        buffer.clear();
        
        let mut piece_cells = Vec::with_capacity(ph as usize);
        for _ in 0..ph {
            if handle.read_line(&mut buffer).unwrap() == 0 { break; }
            {
                 let line = buffer.trim_end(); // Don't trim start, leading spaces might matter?
                 // No, piece shapes usually don't have leading spaces on the line itself unless valid?
                 // Actually they might. "  ##"
                 // Check example:
                 // Piece 2 2:
                 // .#
                 // #.
                 // It seems to be raw characters.
                 // So we should capture the line content properly.
                 // but `read_line` includes `\n`.
                 piece_cells.push(line.chars().collect::<Vec<char>>());
            }
            buffer.clear();
        }
        
        let piece = Piece { width: pw, height: ph, cells: piece_cells };
        
        // Solve and Move
        let mv = solve(player, &grid, &piece);
        
        // Output X Y (Col Row)
        println!("{} {}", mv.x, mv.y);
    }
}
