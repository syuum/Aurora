pub struct FrameCodec;

impl FrameCodec {
    /// Prepend 4-byte length prefix to message
    pub fn encode(message: &[u8]) -> Vec<u8> {
        let len = message.len() as u32;
        let mut frame = len.to_be_bytes().to_vec();
        frame.extend_from_slice(message);
        frame
    }

    /// Extract 4-byte length prefix
    pub fn decode(frame: &[u8]) -> Option<(u32, &[u8])> {
        if frame.len() < 4 {
            return None;
        }
        let len = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]);
        if frame.len() < 4 + len as usize {
            return None;
        }
        Some((len, &frame[4..4 + len as usize]))
    }
}
