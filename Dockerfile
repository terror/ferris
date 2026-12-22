FROM oven/bun:1 AS web

WORKDIR /app
COPY www/package.json www/bun.lock ./
RUN bun install --frozen-lockfile
COPY www .
RUN bun run build

FROM rust:1-slim-trixie AS server

WORKDIR /app
COPY . .
COPY --from=web /app/dist www/dist
RUN cargo build --release --locked

FROM debian:trixie-slim AS railway

ADD --checksum=sha256:eac856867cad046f08f02bf6e5ae009cd483fd0fd36a68033d0ec05de97403d9 \
  https://github.com/railwayapp/cli/releases/download/v5.91.2/railway-v5.91.2-x86_64-unknown-linux-musl.tar.gz \
  /railway.tar.gz
RUN tar --extract --file /railway.tar.gz --directory /usr/local/bin railway

FROM debian:trixie-slim

RUN apt-get update \
  && apt-get install --no-install-recommends --yes ca-certificates curl \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /data

COPY --from=railway /usr/local/bin/railway /usr/local/bin/railway
COPY --from=server /app/target/release/ferris /usr/local/bin/ferris

ARG RAILWAY_GIT_COMMIT_SHA

ENV FERRIS_ADDRESS=0.0.0.0
ENV FERRIS_SANDBOX_IMAGE=ghcr.io/terror/ferris-sandbox:$RAILWAY_GIT_COMMIT_SHA
ENV RAILWAY_NO_AUTO_UPDATE=1
ENV RAILWAY_NO_TELEMETRY=1

EXPOSE 8080

CMD ["ferris", "serve"]
