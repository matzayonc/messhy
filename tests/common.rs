pub fn init_crypto() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
}

pub fn init_tracing() {
    use tracing_subscriber::{EnvFilter, fmt};

    let _ = fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with_test_writer()
        .try_init();
}

pub fn init() {
    init_crypto();
    init_tracing();
}
