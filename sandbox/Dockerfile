FROM rust:1-slim-trixie

WORKDIR /playground

COPY . .

RUN RUSTC_WORKSPACE_WRAPPER=/playground/bin/capture cargo build --locked \
  && test -s arguments \
  && ln -s "$(rustc --print sysroot)/bin/rustc" rustc

USER nobody

WORKDIR /tmp

ENTRYPOINT ["/playground/bin/run"]
