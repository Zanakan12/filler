use std::io::{self, BufRead, Write, Read};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct GameState {
    history: Vec<String>,
}

fn main() -> std::io::Result<()> {
    // Store ALL JSON states in order
    let state = Arc::new(Mutex::new(GameState {
        history: Vec::new(),
    }));

    let state_reader = state.clone();
    
    // Thread to read stdin and update state
    thread::spawn(move || {
        let stdin = io::stdin();
        let handle = stdin.lock();
        
        let mut width = 0;
        let mut height = 0;
        let mut current_grid: Vec<String> = Vec::new();
        let mut reading_grid = false;
        
        // Iterator over lines
        let mut lines = handle.lines();
        
        while let Some(line_res) = lines.next() {
            let line = line_res.unwrap();
            println!("{}", line);
            
            if line.starts_with("Anfield") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    width = parts[1].parse().unwrap_or(0);
                    let h_str = parts[2].trim_end_matches(':');
                    height = h_str.parse().unwrap_or(0);
                    reading_grid = true;
                    current_grid.clear();
                }
            } else if reading_grid {
                if line.trim().starts_with("0123") { continue; }
                let parts: Vec<&str> = line.split_whitespace().collect();
                
                // Grid row detection
                if parts.len() >= 2 && parts[0].chars().all(char::is_numeric) {
                     current_grid.push(parts[1].to_string());
                } else if line.starts_with("Piece") {
                    reading_grid = false;
                     // Parse Piece
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    let mut pw = 0;
                    let mut ph = 0;
                    if parts.len() >= 3 {
                        pw = parts[1].parse().unwrap_or(0);
                        let h_str = parts[2].trim_end_matches(':');
                        ph = h_str.parse().unwrap_or(0);
                    }
                    
                    let mut piece_rows: Vec<String> = Vec::new();
                    for _ in 0..ph {
                         if let Some(pl_res) = lines.next() {
                            let pl = pl_res.unwrap();
                            println!("{}", pl);
                            piece_rows.push(pl);
                         }
                    }
                    
                     // Calc scores
                    let mut p1 = 0;
                    let mut p2 = 0;
                     for r in &current_grid {
                        for c in r.chars() {
                            if c == 'a' || c == '@' { p1 += 1; }
                            if c == 's' || c == '$' { p2 += 1; }
                        }
                    }
                    
                    let grid_json = current_grid.iter()
                        .map(|s| format!("\"{}\"", s))
                        .collect::<Vec<_>>()
                        .join(",");
                        
                    let piece_json = piece_rows.iter()
                        .map(|s| format!("\"{}\"", s))
                        .collect::<Vec<_>>()
                        .join(",");
                    
                    let json = format!(
                        "{{\"width\":{},\"height\":{},\"p1_score\":{},\"p2_score\":{},\"grid\":[{}],\"piece\":{{\"width\":{},\"height\":{},\"cells\":[{}]}}}}",
                        width, height, p1, p2, grid_json, pw, ph, piece_json
                    );
                    
                    {
                        let mut g = state_reader.lock().unwrap();
                        g.history.push(json);
                    }
                }
            }
        }
    });

    let listener = TcpListener::bind("0.0.0.0:8080")?;
    eprintln!("Visualizer running on http://localhost:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state_clone = state.clone();
                thread::spawn(move || {
                    handle_client(stream, state_clone);
                });
            }
            Err(e) => eprintln!("Connection failed: {}", e),
        }
    }
    Ok(())
}

fn handle_client(mut stream: TcpStream, state: Arc<Mutex<GameState>>) {
    let mut buffer = [0; 1024];
    if let Ok(_) = stream.read(&mut buffer) {
        let request = String::from_utf8_lossy(&buffer);
        
        if request.starts_with("GET /events ") {
            let response = "HTTP/1.1 200 OK\r\n\
                            Content-Type: text/event-stream\r\n\
                            Cache-Control: no-cache\r\n\
                            Connection: keep-alive\r\n\
                            Access-Control-Allow-Origin: *\r\n\r\n";
            if let Err(_) = stream.write_all(response.as_bytes()) { return; }
            
            let mut cursor = 0;
            
            loop {
                let mut updates_to_send = Vec::new();
                {
                    let g = state.lock().unwrap();
                    if cursor < g.history.len() {
                        // Gather all new messages
                        for i in cursor..g.history.len() {
                            updates_to_send.push(g.history[i].clone());
                        }
                        cursor = g.history.len();
                    }
                }
                
                // Send updates
                for json in updates_to_send {
                    let msg = format!("data: {}\n\n", json);
                    if let Err(_) = stream.write_all(msg.as_bytes()) { return; }
                }
                if let Err(_) = stream.flush() { return; }
                
                thread::sleep(Duration::from_millis(50));
            }
        } else {
             let response = "HTTP/1.1 404 Not Found\r\n\r\n";
             let _ = stream.write_all(response.as_bytes());
        }
    }
}
