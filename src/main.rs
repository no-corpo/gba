fn main() {
    // Remove timestamps from logs and begin logging
    env_logger::Builder::from_default_env()
        .format_timestamp(None)
        .init();
    log_panics::init();

    log::info!("Hello World!");
}
