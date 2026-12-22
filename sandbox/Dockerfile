FROM rust:1-slim-trixie

RUN rustup component add clippy rustfmt \
  && rustup toolchain install nightly \
    --component clippy,miri,rust-src,rustfmt \
    --profile minimal

WORKDIR /playground

RUN mkdir arguments toolchains \
  && ln -s "$(rustc --print sysroot)/bin" toolchains/stable \
  && ln -s "$(rustc +nightly --print sysroot)/bin" toolchains/nightly

COPY . .

RUN ARGUMENTS=/playground/arguments/stable \
  RUSTC_WORKSPACE_WRAPPER=/playground/bin/capture \
  cargo build --locked --target-dir target/stable \
  && test -s arguments/stable

RUN ARGUMENTS=/playground/arguments/nightly \
  RUSTC_WORKSPACE_WRAPPER=/playground/bin/capture \
  cargo +nightly build --locked --target-dir target/nightly \
  && test -s arguments/nightly

RUN export MIRI_SYSROOT=/playground/sysroot \
  && cargo +nightly miri setup \
  && ARGUMENTS=/playground/arguments/miri \
    MIRI=/playground/bin/miri \
    cargo +nightly miri run --locked --target-dir target/miri \
  && test -s arguments/miri

USER nobody

WORKDIR /tmp

ENTRYPOINT ["/playground/bin/run"]
