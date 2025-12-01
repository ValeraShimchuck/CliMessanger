use shared::*;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpStream};

// I should try and make a macros that will dynamically create serialization and deserialization for structs
// should I write buffer myself or use existing one? Lets try importing existing one

// then create test structs and transmit data both ways

// also we must make sure that the protocol version matches for both client and server
// otherwise disconnect.

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(IP).await?;
    println!("Connecting to {IP}");

    let message = b"Hello, Tokio!";

    stream.write_all(message).await?;
    println!("Sent: {}", String::from_utf8_lossy(message));

    let mut buffer = vec![0; 1024];
    let n = stream.read(&mut buffer).await?;
    println!("Received: {}", String::from_utf8_lossy(&buffer[..n]));

    Ok(())
}
