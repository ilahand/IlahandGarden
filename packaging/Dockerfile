# Сборочное окружение для .deb: Ubuntu 22.04 (glibc 2.35) + Rust.
# Собирать образ:  docker build -t ilahandgarden-builder packaging
# Запускать сборку: packaging/build-deb-in-docker.sh

FROM ubuntu:22.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential pkg-config curl ca-certificates \
        dpkg-dev binutils \
        libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev \
    && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

WORKDIR /src
