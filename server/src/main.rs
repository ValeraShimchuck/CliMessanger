use std::{io, net::SocketAddr};

use bincode::error::DecodeError;
use shared::{packet::PROTOCOL_HASH, *};
use tokio::{
    io::AsyncWriteExt,
    net::{TcpListener, TcpStream},
};

async fn handle_client(
    socket: &mut TcpStream,
    addr: &SocketAddr,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let n = match shared::packet::read_from_network(socket).await {
            Ok(n) => n,
            Err(e) => {
                if let Some(io_err) = e.downcast_ref::<io::Error>() {
                    if io_err.kind() == io::ErrorKind::UnexpectedEof {
                        println!("Closed connection with: {}", addr);
                        return Ok(());
                    }
                    println!("Io error");
                }

                if let Some(decoding_err) = e.downcast_ref::<DecodeError>() {
                    match decoding_err {
                        DecodeError::UnexpectedEnd { additional } => {
                            println!("Couldn't read {} more bytes", additional);
                        },
                        &_ => {}
                    };
                    println!("Received decoding error");
                }


                return Err(e);
            }
        };

        match n {
            packet::NetworkPacket::Handshake {
                protocol_hash,
                version,
            } => {
                let message = if protocol_hash != PROTOCOL_HASH {
                    format!(
                        "Invalid protocol hash {}, expected {}. Received version {}, server version {}.", 
                        protocol_hash,
                         PROTOCOL_HASH,
                          version, "1.0.0".to_string() // replace it in the future
                        ).to_string()
                } else {
                    "Successfully ended Handshake".to_string()
                };
                shared::packet::NetworkPacket::Disconnect { message: message }
                    .write_to_network(socket)
                    .await?;
                socket.shutdown().await?;
                return Ok(());
            }
            _ => {
                shared::packet::NetworkPacket::Disconnect {
                    message: "IllegalPacket".to_string(),
                }
                .write_to_network(socket)
                .await?;
                socket.shutdown().await?;
                return Err(Box::new(shared::error::NetworkError::IllegalPacket(
                    n.get_name().to_string(),
                )));
            }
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
            if let Err(e) = handle_client(&mut socket, &addr).await {
                eprintln!("Error in {}: {}", addr, e);
            }
        });
    }
}
