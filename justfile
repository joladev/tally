default:
    @just --list

test:
    cargo nextest run

lint:
    cargo fmt --check
    cargo clippy --all-targets -- --deny warnings

fmt:
    cargo fmt

dev:
    RUST_LOG=info cargo run --release

geoip:
      curl --fail --location --create-dirs --output geoip/user-country.mmdb https://github.com/sapics/ip-location-db/releases/download/latest/user-country.mmdb
