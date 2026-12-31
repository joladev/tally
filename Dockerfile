FROM rust:1.101.0-slim-trixie AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked && mkdir /data

FROM gcr.io/distroless/cc-debian13@sha256:d3060f1f46d2e4b2e11b5dfc1244df4402ec9f3e3cc2ecca5eae6bd1ee76890a
COPY --from=build /src/target/release/tally /usr/local/bin/tally
COPY --from=build --chown=nonroot:nonroot /data /data
ENV TALLY_DATA_DIR=/data
EXPOSE 3000/tcp 5515/tcp 5514/udp
USER nonroot
ENTRYPOINT ["/usr/local/bin/tally"]
