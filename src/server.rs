mod protocol;
use protocol::Packet;
use tokio::net::UdpSocket;
use std::io;

// Using bind we can create a simple echo server that sends and recv’s with many different clients
#[tokio::main]
async fn main() -> io::Result<()> {
println!("RELIC UDP SERVER STARTING...");

//bind port 
let socket = UdpSocket::bind("127.0.0.1:8080").await?;

//print for us to see the local address this was bound to. 
 println!("Server listening on {}", socket.local_addr()?);

 //buffer to recieve data
 let mut buf = vec![0u8; 1024];

//  main server loop to use the recv_from - kinda listening to what we can get. 
 loop {
  let (len, addr) = socket.recv_from(&mut buf).await?;

  //decode as packets 
  if let Some(packet) = Packet::from_bytes(&buf[..len]) {
     println!("RECEIVED Packet #{} from {}", packet.seq_num, addr);
    println!("   Data: {:?}", String::from_utf8_lossy(&packet.data));

    //echo the packet back- first get as bytes then send back 
    let echo_bytes = packet.to_bytes();
    socket.send_to(&echo_bytes, addr).await?;
      println!("ECHOED Packet #{} back\n", packet.seq_num);
  } else {

    println!("Received invalid packet from {}", addr);
  }

  // a print to see what we recieve
  println!("Recieved");
  println!("from: {}", addr);
  println!("Bytes: {}", len ); 
  println!("Data: {:?}", String::from_utf8_lossy(&buf[..len]));

  //echo the data back to sender using send_to method 
  let sent =  socket.send_to(&buf[..len], addr).await?;

  println!("ECHOED {} bytes back to {}\n", sent, addr);
 }


}