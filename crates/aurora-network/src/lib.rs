pub mod ipc_server;
pub mod ipc_client;
pub mod serialization;
pub mod compression;
pub mod framing;
pub mod metrics;

pub use ipc_server::IpcServer;
pub use ipc_client::IpcClient;
pub use serialization::MessageSerializer;
pub use compression::MessageCompressor;
pub use framing::FrameCodec;
pub use metrics::NetworkMetrics;
