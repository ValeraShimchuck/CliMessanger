use std::net::SocketAddr;

use shared::*;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};


async fn handle_client(socket: &mut TcpStream, addr: &SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = vec![0; 1024];
    loop {
        let n = match socket.read(&mut buf).await {
            Ok(0) => {
                println!("Connection closed by: {}", addr);
                return Ok(());
            }
            Ok(n) => n,
            Err(e) => {
                return Err(Box::new(e));
            }
        };

        if let Err(e) = socket.write_all(&buf[..n]).await {
            return Err(Box::new(e));
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    
    let listener = TcpListener::bind(IP).await?;
    println!("Creating server on {IP}!");

    loop {
        let (mut socket, addr) = listener.accept().await?;
        println!("New connection from: {}", addr);

        tokio::spawn(async move {
            if let Err(e) =  handle_client(&mut socket, &addr).await {
                eprintln!("Error in {}: {}", addr, e);
            }
        });
    }
}
