/// Protocol for Reliable UDP -- check readme for more info 
/// 
/// We'll build this step by step:
/// 1. First: Just sequence numbers 
/// 2. Then: ACKs
/// 3. Finally: Timeouts & retransmission

// now the main data packets that we now want to be transmitting 
#[derive(Debug, Clone)]
pub struct Packet {
  pub seq_num: u32,  // to track order of the packets
  pub data: Vec<u8> // Array of bytes (ANY data: text, files, images). plus a vec can hold anything. Everything is bytes in networking 
}

// impl of packets that we will use 
impl Packet {
  /// create new packet from input values
  pub fn new(
  seq_num: u32,
  data: Vec<u8>
  ) -> Self {
    Packet { seq_num, data }
  }
  // SERI - DESERI CORNER
  /// Convert packet to bytes for sending cause that is the expected format 
  /// Format: [seq_num: 4 bytes][data: remaining bytes]
  
  pub fn to_bytes(&self) -> Vec<u8> {
    let mut bytes = Vec::new();

    // Add sequence number (big-endian, 4 bytes)
    bytes.extend_from_slice(&self.seq_num.to_be_bytes());
    
    //add data
    bytes.extend_from_slice(&self.data);

    //return the bytes
    bytes
  }

  /// Parse packet from bytes -- essentially convert from bytes back to packet 
  pub fn from_bytes(bytes: &[u8]) -> Option<Self> {

    // if the bytes are too short
    if bytes.len() < 4 {
      return None 
    }

    //reconstruct the seq_number from first 4 bytes in the vec array cause they are the ones that are the seq_num
    // pk_bytes  = [0, 0, 0, 42, ||  72, 101, 108, 108, 111]

    let seq_num = u32::from_be_bytes([
      bytes[0], bytes[1], bytes[2], bytes[3]
    ]);

    // get data  from index 4 till the end which them are the data 

    let data = bytes[4..].to_vec();

    //construct using Packet struct 
    Some(Packet { seq_num, data })
  }
}



#[cfg(test)]

mod tests {
  use super::*;

  #[test]
  fn test_packet_seri_deseri () {

  // assume we build an original packet 
  let original = Packet::new(42, b"Hello, my Alpha System".to_vec());

  //convert to bytes
  let bytes =  original.to_bytes();

  // convert back 
  let decoded = Packet::from_bytes(&bytes).unwrap();

  // Check they match
  assert_eq!(original.seq_num, decoded.seq_num);
  assert_eq!(original.data, decoded.data);

  }
  

   #[test]
    fn test_packet_with_empty_data() {
        let packet = Packet::new(100, vec![]);
        let bytes = packet.to_bytes();
        let decoded = Packet::from_bytes(&bytes).unwrap();
        
        assert_eq!(packet.seq_num, decoded.seq_num);
        assert_eq!(packet.data.len(), 0);
    }
}



