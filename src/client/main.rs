use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::io::{BufRead, BufReader};
use std::time::Duration;
use std::fs::File;
use georuggine::common::{Message, Position};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Georuggine Client...");

    let mut stream = TcpStream::connect("127.0.0.1:8080").await?;
    println!("Connected to server!");

    // 1. Fase di Login
    let mut user_input = String::new();
    let mut pass_input = String::new();

    print!("Username: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut user_input)?;
    print!("Password: ");
    io::stdout().flush()?;
    io::stdin().read_line(&mut pass_input)?;

    let login_msg = Message::Login { username: user_input.trim().to_string(), password: pass_input.trim().to_string() };
    stream.write_all(&serde_json::to_vec(&login_msg)?).await?;

    let mut auth_buf = [0; 1024];
    let n = stream.read(&mut auth_buf).await?;
    if let Ok(Message::AuthResponse { success, message }) = serde_json::from_slice(&auth_buf[..n]) {
        if !success {
            println!("Login failed: {}", message);
            return Ok(());
        }
        println!("Login successful: {}", message);
    }

    // 2. Caricamento percorso
    let file = File::open("route.txt")?;
    let reader = std::io::BufReader::new(file);
    let mut coordinates = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() == 4 {
            let lat: f64 = parts[0].trim().parse()?;
            let lon: f64 = parts[1].trim().parse()?;
            let city = parts[2].trim().to_string();
            let delay: u64 = parts[3].trim().parse()?;
            coordinates.push((Position { latitude: lat, longitude: lon, label: Some(city) }, delay));
        }
    }

    // 3. Loop principale (Invio Posizione + Ricezione Broadcast)
    let (mut reader, mut writer) = stream.into_split();
    
    // Task per ricevere messaggi dalla centrale
    tokio::spawn(async move {
        let mut buf = [0; 1024];
        while let Ok(n) = reader.read(&mut buf).await {
            if n == 0 { break; }
            if let Ok(Message::TextMessage { from, content, .. }) = serde_json::from_slice(&buf[..n]) {
                println!("\n*** MESSAGE FROM {}: {} ***", from.to_uppercase(), content);
            }
        }
    });

    // Loop invio posizioni
    for (pos, delay) in coordinates {
        let msg = Message::UpdatePosition(pos.clone());
        let _ = writer.write_all(&serde_json::to_vec(&msg)?).await;
        println!("Sent update: {} ({:.3}, {:.3})", pos.label.as_ref().unwrap(), pos.latitude, pos.longitude);
        tokio::time::sleep(Duration::from_secs(delay)).await;
    }

    println!("Route finished.");
    Ok(())
}
