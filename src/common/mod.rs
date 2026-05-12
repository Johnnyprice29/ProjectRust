use serde::{Deserialize, Serialize};

/// Rappresenta le coordinate geografiche
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    pub label: Option<String>, // Nome della città o tappa
}

/// Stati possibili di un utente
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub enum UserState {
    Disconnected,
    Still,
    Moving,
}

/// Messaggio scambiato tra client e server
#[derive(Debug, Serialize, Deserialize)]
pub enum Message {
    Register { username: String, password: String },
    Login { username: String, password: String },
    AuthResponse { success: bool, message: String }, // Risposta del server al login
    UpdatePosition(Position),
    TextMessage { from: String, to: Option<String>, content: String },
}
