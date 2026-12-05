export RUST_LOG := "info"

run *args:
    cargo run -- {{args}}

