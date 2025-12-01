pub const IP: &str = "127.0.0.1:8080";

pub mod error {
    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum NetworkError {
        #[error("Packet size {0} exceeded limit {1}")]
        PacketSizeExceeded(u32, u32),
        #[error("Unexpected packet {0}")]
        IllegalPacket(String),
    }
}

pub mod packet;
// pub use packet::*;
