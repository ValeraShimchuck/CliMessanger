use proc_macroses::*;

#[protocol_module]
pub mod packet {

    pub const PACKET_SIZE_LIMIT: u32 = 1_000_000;

    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpStream,
    };

    use crate::error::NetworkError;

    #[derive(Debug)]
    pub enum NetworkPacket {
        Handshake {
            // IMPORTANT NOTE, DO NOT CHANGE THE ORDER OF THIS PACKET
            protocol_hash: u64,
            version: String,
        },
        Disconnect {
            message: String,
        },
    }

    impl NetworkPacket {
        pub async fn write_to_network(
            &self,
            stream: &mut TcpStream,
        ) -> Result<(), Box<dyn std::error::Error>> {
            let data = bincode::serde::encode_to_vec(self, bincode::config::standard())?;
            let data_size: u32 = data.len().try_into()?;
            if data_size > PACKET_SIZE_LIMIT {
                return Err(Box::new(NetworkError::PacketSizeExceeded(
                    data_size,
                    PACKET_SIZE_LIMIT,
                )));
            }
            println!("Writing {} bytes of data.", data_size);
            stream.write_u32(data_size).await?;
            stream.write_all(&data).await?;
            Ok(())
        }
    }

    pub async fn read_from_network(
        stream: &mut TcpStream,
    ) -> Result<NetworkPacket, Box<dyn std::error::Error>> {
        let length = stream.read_u32().await?;
        println!("Received {} bytes of data.", length);
        let mut data: Vec<u8> = vec![0; length.try_into()?];
        stream.read_exact(&mut data).await?;
        let packet: NetworkPacket =
            bincode::serde::decode_from_slice(&data, bincode::config::standard())?.0; // error, not enough bytes
        Ok(packet)
    }
}
