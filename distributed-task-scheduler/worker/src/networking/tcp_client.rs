#![allow(dead_code)]

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

pub struct TcpClient {
    stream: Option<TcpStream>,
}

impl TcpClient {
    pub fn new() -> Self {
        Self { stream: None }
    }

    pub async fn connect(&mut self, addr: &str) -> Result<(), String> {
        let stream = TcpStream::connect(addr)
            .await
            .map_err(|e| format!("Failed to connect: {}", e))?;
        self.stream = Some(stream);
        Ok(())
    }

    pub async fn send(&mut self, data: &[u8]) -> Result<(), String> {
        if let Some(stream) = &mut self.stream {
            stream
                .write_all(data)
                .await
                .map_err(|e| format!("Failed to send: {}", e))?;
            Ok(())
        } else {
            Err("Not connected".into())
        }
    }

    pub async fn disconnect(&mut self) -> Result<(), String> {
        if let Some(stream) = self.stream.take() {
            stream
                .into_std()
                .map_err(|e| format!("Failed to shutdown: {}", e))?;
        }
        Ok(())
    }
}
