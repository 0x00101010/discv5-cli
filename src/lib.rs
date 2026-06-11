#![warn(missing_docs)]
#![warn(unused_extern_crates)]
#![forbid(unsafe_code)]

//! Core library for the discv5 cli.

/// Discovery v5 protocol version used by Base.
pub const BASE_V0_PROTOCOL_VERSION: [u8; 6] = *b"basev0";

/// Returns the Base-specific protocol identity for discv5 packets.
pub fn base_v0_protocol_identity() -> discv5::ProtocolIdentity {
    discv5::ProtocolIdentity {
        protocol_id: BASE_V0_PROTOCOL_VERSION,
        ..Default::default()
    }
}

/// Creates a discv5 config builder preconfigured for Base's protocol identity.
pub fn base_v0_config_builder(listen_config: discv5::ListenConfig) -> discv5::ConfigBuilder {
    let mut builder = discv5::ConfigBuilder::new(listen_config);
    builder.protocol_identity(base_v0_protocol_identity());
    builder
}

/// Cli Handlers
pub mod cli;

/// Packet Handlers
pub mod packet;

/// Request ENR Handlers
pub mod request_enr;

/// Server Handlers
pub mod server;

/// Utility functions
pub mod utils;
