FROM rust:1.85-slim-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY tools ./tools
RUN cargo build --release --locked -p burner-control-plane

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 --create-home burner
WORKDIR /var/lib/burner
COPY --from=builder /src/target/release/burner-control-plane /usr/local/bin/burner-control-plane
RUN chown -R burner:burner /var/lib/burner
USER burner
EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/burner-control-plane"]
