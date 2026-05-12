use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, AsyncBufReadExt};
use sysinfo::{System, CpuRefreshKind, RefreshKind};
use std::time::Duration;
use chrono::Local;
use georuggine::common::{Message, Position, UserState};
use tokio::sync::broadcast;
use std::fs::OpenOptions;
use std::io::Write;
use tokio::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Georuggine Server...");

    // Canale per il Broadcast (Personalizzazione 6)
    let (tx, _rx) = broadcast::channel::<String>(10);
    let tx_clone = tx.clone();

    // Avvia il thread per il monitoraggio della CPU
    tokio::spawn(async move {
        let mut sys = System::new_with_specifics(
            RefreshKind::new().with_cpu(CpuRefreshKind::everything()),
        );
        loop {
            tokio::time::sleep(Duration::from_secs(120)).await;
            sys.refresh_cpu();
            let usage: f32 = sys.global_cpu_info().cpu_usage();
            println!("[{}] CPU Usage: {:.2}%", Local::now().format("%Y-%m-%d %H:%M:%S"), usage);
        }
    });

    // Task per leggere messaggi da tastiera e inviarli in Broadcast
    tokio::spawn(async move {
        let stdin = tokio::io::stdin();
        let mut reader = BufReader::new(stdin).lines();
        println!("Type a message and press Enter to BROADCAST to all vehicles:");
        while let Ok(Some(line)) = reader.next_line().await {
            if !line.trim().is_empty() {
                let _ = tx_clone.send(line.trim().to_string());
                println!(">>> Broadcast sent: {}", line);
            }
        }
    });

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Server listening on 127.0.0.1:8080");

    loop {
        let (mut socket, addr) = listener.accept().await?;
        let tx = tx.clone();
        let mut rx = tx.subscribe();

        tokio::spawn(async move {
            println!("New client connected: {:?}", addr);

            let mut last_pos: Option<Position> = None;
            let mut last_change_time = Instant::now();
            let mut current_state = UserState::Disconnected;
            
            let mut total_distance = 0.0;
            let start_time = Instant::now();
            let mut last_update_time = Instant::now();

            let mut authenticated = false;
            let mut username = String::from("Unknown");

            loop {
                let mut data_buf = [0; 1024];
                tokio::select! {
                    // Ascolta messaggi dal Client
                    result = socket.read(&mut data_buf) => {
                        match result {
                            Ok(0) => break,
                            Ok(n) => {
                                if let Ok(msg) = serde_json::from_slice::<Message>(&data_buf[..n]) {
                                    match msg {
                                        Message::Login { username: u, password: p } => {
                                            // Aggiunto utente Francesco (Personalizzazione 4)
                                            if (u == "john" && p == "rust123") || (u == "francesco" && p == "rust456") {
                                                authenticated = true;
                                                username = u;
                                                let resp = Message::AuthResponse { success: true, message: "Welcome!".to_string() };
                                                let _ = socket.write_all(&serde_json::to_vec(&resp).unwrap()).await;
                                                println!("User {} logged in from {:?}", username, addr);
                                            } else {
                                                let resp = Message::AuthResponse { success: false, message: "Invalid credentials".to_string() };
                                                let _ = socket.write_all(&serde_json::to_vec(&resp).unwrap()).await;
                                            }
                                        },
                                        Message::UpdatePosition(pos) if authenticated => {
                                            if let Some(lp) = &last_pos {
                                                if lp.latitude != pos.latitude || lp.longitude != pos.longitude {
                                                    let d = calculate_distance(lp.latitude, lp.longitude, pos.latitude, pos.longitude);
                                                    total_distance += d;
                                                    
                                                    // Correzione Velocità (Personalizzazione 5):
                                                    // Simuliamo che ogni secondo di test sia pari a 5 minuti (300s)
                                                    let elapsed_real = last_update_time.elapsed().as_secs_f64();
                                                    let simulated_hours = (elapsed_real * 300.0) / 3600.0; 
                                                    
                                                    if simulated_hours > 0.0 {
                                                        let speed = d / simulated_hours;
                                                        println!(">>> {} Speed: {:.2} km/h | Total: {:.2} km", username, speed, total_distance);
                                                    }
                                                    
                                                    current_state = UserState::Moving;
                                                    last_change_time = Instant::now();
                                                    last_pos = Some(pos.clone());
                                                    last_update_time = Instant::now();
                                                } else if current_state == UserState::Moving && last_change_time.elapsed() > Duration::from_secs(10) {
                                                    current_state = UserState::Still;
                                                    println!("[{}] Vehicle {} is now STILL", Local::now().format("%H:%M:%S"), username);
                                                }
                                            } else {
                                                last_pos = Some(pos.clone());
                                                last_update_time = Instant::now();
                                                current_state = UserState::Moving;
                                            }

                                            println!("[{}] {} @ {} ({:.3}, {:.3}) | {:?}", 
                                                Local::now().format("%H:%M:%S"), username, 
                                                pos.label.as_deref().unwrap_or(""), pos.latitude, pos.longitude, current_state);

                                            let mut file = OpenOptions::new().create(true).append(true).open("positions_log.csv").unwrap();
                                            writeln!(file, "{}, {}, {}, {}, {:?}", Local::now().to_rfc3339(), username, pos.latitude, pos.longitude, current_state).unwrap();
                                        },
                                        _ => {}
                                    }
                                }
                            },
                            Err(_) => break,
                        }
                    }
                    // Ascolta messaggi Broadcast dal Server e inviali al Client
                    Ok(bc_msg) = rx.recv() => {
                        let msg = Message::TextMessage { from: "Central".to_string(), to: None, content: bc_msg };
                        let _ = socket.write_all(&serde_json::to_vec(&msg).unwrap()).await;
                    }
                }
            }

            let total_time = start_time.elapsed().as_secs();
            println!("\n--- TRIP SUMMARY FOR {} ---", username);
            println!("Total Distance: {:.2} km | Time: {}s", total_distance, total_time);
            println!("-------------------------------\n");
        });
    }
}

fn calculate_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2) + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    r * (2.0 * a.sqrt().atan2((1.0 - a).sqrt()))
}
