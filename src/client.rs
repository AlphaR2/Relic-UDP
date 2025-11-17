mod protocol;
use protocol::Packet;
use tokio::{time::sleep, net::UdpSocket};
use std::{io, time::Duration};

#[tokio::main]
async fn main() -> io::Result<()> {
println!("📡RELIC UDP CLIENT STARTING...");

//bind port 
let socket: UdpSocket = UdpSocket::bind("127.0.0.1:0").await?;
let server_addr = "127.0.0.1:8080";

 println!("Client: {}", socket.local_addr()?);
println!("Server: {}\n", server_addr);

//message to send to relic server
for seq_num in 1..=5 {
  let messg  = format!("Hallo from Packet #{}", seq_num);

  //create packet with sequence number 
  let packet =  Packet::new(seq_num, messg.as_bytes().to_vec());
  let bytes = packet.to_bytes();

    println!("SENDING Packet #{}: {}", seq_num, messg);
    socket.send_to(&bytes, server_addr).await?;

    sleep(Duration::from_millis(100)).await;
  //wait for reply. here we construct a vec up to 1024 just enough space for whatever we recieve
  let mut buf = vec![0u8; 1024];
  let (len, _) = socket.recv_from(&mut buf).await?;

  //decode reply 
  if let Some(reply_packet) = Packet::from_bytes(&buf[..len]) {
    // print back the seq number and the string as original 
    println!("RECEIVED Packet #{}: {:?}\n", reply_packet.seq_num,String::from_utf8_lossy(&reply_packet.data));
  } else { println!("Failed to decode packet!\n");}
}

println!("All packets sent successfully!");
Ok(())
}


