use shared::{
    packet::{NetworkPacket, PROTOCOL_HASH, read_from_network},
    *,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

// I should try and make a macros that will dynamically create serialization and deserialization for structs
// should I write buffer myself or use existing one? Lets try importing existing one

// then create test structs and transmit data both ways

// also we must make sure that the protocol version matches for both client and server
// otherwise disconnect.

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(IP).await?;
    let handshake = NetworkPacket::Handshake {
        protocol_hash: PROTOCOL_HASH,
        version: "1.0.0".to_string(),
    };

    println!("Connecting to {IP}");

    handshake.write_to_network(&mut stream).await?;

    println!("Sent handshake");

    let packet = read_from_network(&mut stream).await?;
    match packet {
        NetworkPacket::Disconnect { message } => {
            println!("Disconnected: {}", message);
        }
        _ => {
            println!("Unknown packet {}", packet.get_name().to_string());
            stream.shutdown().await?;
        }
    }
    Ok(())
}
