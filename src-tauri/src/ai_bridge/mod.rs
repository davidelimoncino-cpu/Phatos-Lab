// Modulo AI Bridge - Comunicazione con Ollama
// Tutti i commenti in italiano

use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Risposta da Ollama
#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaResponse {
    pub response: String,
}

/// Placeholder per funzioni AI
pub async fn send_to_ollama(prompt: &str) -> Result<String, reqwest::Error> {
    let _client = Client::new();
    // Implementazione futura
    Ok(prompt.to_string())
}
