FROM docker.io/library/rust:1.100.0-slim-trixie

# Build dependencies for the checksummed GNU bc 1.08.2 reference,
# plus tools the official suite and starter harness need.
RUN apt-get update && apt-get install -y --no-install-recommends \
    ed python3 ca-certificates curl make gcc libc6-dev texinfo \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add clippy

ARG GNU_VERSION=1.08.2
ARG GNU_SHA256=ae470fec429775653e042015edc928d07c8c3b2fc59765172a330d3d87785f86
ARG GNU_TARBALL=bc-1.08.2.tar.gz
RUN curl -fsSL -o /tmp/gnu.tarball "https://ftpmirror.gnu.org/gnu/bc/bc-1.08.2.tar.gz" \
    && echo "${GNU_SHA256}  /tmp/gnu.tarball" | sha256sum -c \
    && mkdir /tmp/gb && tar -xzf /tmp/gnu.tarball -C /tmp/gb \
    && cd /tmp/gb/bc-1.08.2 && ./configure --prefix=/usr/local >/dev/null && make -j"$(nproc)" >/dev/null && make install >/dev/null \
    && /usr/local/bin/bc --version | head -n 1 \
    && cd / && rm -rf /tmp/gb /tmp/gnu.tarball

WORKDIR /work
