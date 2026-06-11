use discv5::ListenConfig;
use discv5_cli::{base_v0_config_builder, base_v0_protocol_identity, BASE_V0_PROTOCOL_VERSION};

#[test]
fn base_protocol_identity_uses_basev0() {
    assert_eq!(
        base_v0_protocol_identity().protocol_id,
        BASE_V0_PROTOCOL_VERSION
    );
}

#[test]
fn base_config_builder_sets_basev0_protocol_identity() {
    let listen_config =
        ListenConfig::from_ip(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 0);
    let config = base_v0_config_builder(listen_config).build();

    assert_eq!(
        config.protocol_identity.protocol_id,
        BASE_V0_PROTOCOL_VERSION
    );
}
