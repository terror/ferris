FROM rust:1-slim-trixie

RUN rustup component add clippy rustfmt

WORKDIR /playground

COPY . .

RUN RUSTC_WORKSPACE_WRAPPER=/playground/bin/capture cargo build --locked \
  && test -s arguments \
  && ln -s "$(rustc --print sysroot)/bin" toolchain

USER nobody

WORKDIR /tmp

ENTRYPOINT ["/playground/bin/run"]
