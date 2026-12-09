# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

ARG BASE_IMAGE=docker.io/library/debian:trixie@sha256:3352c2e13876c8a5c5873ef20870e1939e73cb9a3c1aeba5e3e72172a85ce9ed
ARG RUST_IMAGE=docker.io/library/rust:1.99.1-trixie@sha256:931c2c0531a8b143e044f0f3914dfe802f15bb3d1955f0b657e9359327ac2ffc
ARG PIPEWIRE_VERSION=1.6.11
# Stable 1.6 backport of libcamera 0.8 support, not yet in a release tag.
ARG PIPEWIRE_COMMIT=15c4a92ceae560a4e8c6c14b8c338db075860a57
ARG RPI_LIBCAMERA_VERSION=0.8.0+rpt20261104-1

FROM ${BASE_IMAGE} AS package-repositories

ARG DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates=20250419+deb13u1 \
    curl=8.14.1-2+deb13u7 \
    gpg=2.4.7-21+deb13u1+b5 \
  && rm -rf /var/lib/apt/lists/*

# Prefer the Raspberry Pi package line for the camera stack.
COPY scripts/docker-configure-raspberrypi-apt.sh /tmp/configure-raspberrypi-apt.sh
RUN sh /tmp/configure-raspberrypi-apt.sh \
  && rm -f /tmp/configure-raspberrypi-apt.sh

FROM ghcr.io/grpc-ecosystem/grpc-health-probe:v0.4.51@sha256:cc4ff9327e602119103bedef448eec26f8ba02bce5c81107cb3685c360c4a6c0 AS grpc-health-probe

FROM package-repositories AS pipewire-build

ARG DEBIAN_FRONTEND=noninteractive
ARG PIPEWIRE_VERSION
ARG PIPEWIRE_COMMIT
ARG RPI_LIBCAMERA_VERSION

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential=12.12 \
    gettext-base=0.23.1-2 \
    git=1:2.47.3-0+deb13u1 \
    libcamera-dev="${RPI_LIBCAMERA_VERSION}" \
    libdbus-1-dev=1.16.6-0+deb13u1 \
    libglib2.0-dev=2.84.4-3~deb13u5 \
    libudev-dev=257.13-1~deb13u1 \
    libwebrtc-audio-processing-dev=1.3-3+b1 \
    meson=1.7.0-1 \
    ninja-build=1.12.1-1* \
    pkg-config=1.8.1-4 \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /tmp
RUN git clone --branch "${PIPEWIRE_VERSION}" --depth 1 \
      https://gitlab.freedesktop.org/pipewire/pipewire.git pipewire-src \
  && git -C pipewire-src fetch --depth 1 origin "${PIPEWIRE_COMMIT}" \
  && git -C pipewire-src checkout --detach "${PIPEWIRE_COMMIT}" \
  && test "$(git -C pipewire-src rev-parse HEAD)" = "${PIPEWIRE_COMMIT}" \
  && git -C pipewire-src rev-parse HEAD > pipewire-src/source-revision

WORKDIR /tmp/pipewire-src
RUN arch="$(dpkg-architecture -qDEB_HOST_MULTIARCH)" \
  && meson setup build \
      --prefix=/usr \
      --libdir="/usr/lib/${arch}" \
      -Ddocs=disabled \
      -Dman=disabled \
      -Dexamples=disabled \
      -Dtests=disabled \
      -Dsession-managers=[] \
      -Decho-cancel-webrtc=enabled \
      -Dlibcamera=enabled \
      -Dpipewire-jack=disabled \
      -Drlimits-install=false \
  && meson compile -C build \
  && DESTDIR=/opt/pipewire-root meson install -C build

# Check the source-built installation, not distro-provided PipeWire files.
RUN exceptions="$(find /opt/pipewire-root \( -name 'libspa-alsa.so*' -o -name 'libjackserver.so*' \) -print -quit)" \
  && test -z "$exceptions" \
  || { echo "Review PipeWire license exceptions: $exceptions" >&2; exit 1; }

FROM ${RUST_IMAGE} AS media-service-build

ARG EXPECTED_RUST_VERSION
RUN if [ -n "$EXPECTED_RUST_VERSION" ]; then \
      actual="$(rustc --version)"; \
      case "$actual" in \
        "rustc $EXPECTED_RUST_VERSION "*) ;; \
        *) echo "Rust compiler mismatch: expected $EXPECTED_RUST_VERSION, found $actual" >&2; exit 1 ;; \
      esac; \
    fi

ARG DEBIAN_FRONTEND=noninteractive

WORKDIR /src

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential=12.12 \
    libclang-common-19-dev=1:19.1.7-3+b1 \
    libclang1-19=1:19.1.7-3+b1 \
    libdbus-1-dev=1.16.6-0+deb13u1 \
    libglib2.0-dev=2.84.4-3~deb13u5 \
    libudev-dev=257.13-1~deb13u1 \
    pkg-config=1.8.1-4 \
    protobuf-compiler=3.21.12-11+deb13u1 \
  && rm -rf /var/lib/apt/lists/*

COPY --from=pipewire-build /opt/pipewire-root/usr/ /usr/
COPY Cargo.toml Cargo.lock build.rs ./
COPY proto ./proto
COPY src ./src

ARG MEDIA_SERVICE_FEATURES
RUN if [ -n "${MEDIA_SERVICE_FEATURES}" ]; then \
      cargo build --locked --release --bins --features "${MEDIA_SERVICE_FEATURES}"; \
    else \
      cargo build --locked --release --bins; \
    fi

FROM package-repositories AS media-service-runtime

LABEL org.opencontainers.image.licenses="Apache-2.0"

ARG DEBIAN_FRONTEND=noninteractive
ARG MEDIA_SERVICE_UID=10001
ARG MEDIA_SERVICE_GID=10001
ARG RPI_LIBCAMERA_VERSION

RUN apt-get update && apt-get install -y --no-install-recommends \
    libasound2t64=1.2.14-1+deb13u1 \
    libavahi-client3=0.8-16 \
    libcamera-ipa="${RPI_LIBCAMERA_VERSION}" \
    libcamera-v4l2="${RPI_LIBCAMERA_VERSION}" \
    libcamera0.8="${RPI_LIBCAMERA_VERSION}" \
    libcap2-bin=1:2.75-10+deb13u1+b3 \
    libdbus-1-3=1.16.6-0+deb13u1 \
    libdrm2=2.4.124-2 \
    libgbm1=25.0.7-2+deb13u1 \
    libglib2.0-0t64=2.84.4-3~deb13u5 \
    libpisp1=1.8.0-1 \
    libsystemd0=257.13-1~deb13u1 \
    libudev1=257.13-1~deb13u1 \
    libunwind8=1.8.1-0.1 \
    libv4l-0t64=1.30.1-1 \
    libwebrtc-audio-processing-1-3=1.3-3+b1 \
    wireplumber=0.5.8-2 \
  && apt-get purge -y --auto-remove curl gpg \
  && rm -f /etc/apt/sources.list.d/raspberrypi.list \
           /etc/apt/preferences.d/raspberrypi-camera \
           /usr/share/keyrings/raspberrypi-archive-keyring.gpg \
           /etc/crypto-policies/back-ends/apt-sequoia.config \
  && rm -rf /var/lib/apt/lists/*

COPY --from=pipewire-build /opt/pipewire-root/usr/ /usr/

COPY --from=pipewire-build \
  /tmp/pipewire-src/COPYING /tmp/pipewire-src/LICENSE \
  /tmp/pipewire-src/source-revision /usr/share/doc/pipewire/
COPY licenses/pipewire.cdx.json /usr/share/doc/pipewire/pipewire.cdx.json

RUN groupadd --system --gid "${MEDIA_SERVICE_GID}" media-service \
  && useradd --system --uid "${MEDIA_SERVICE_UID}" --gid media-service --groups audio,video \
      --create-home --home-dir /home/media-service --shell /usr/sbin/nologin media-service \
  && mkdir -p /run/pipewire \
  && chown -R media-service:media-service /home/media-service /run/pipewire \
  && chmod 711 /run/pipewire

ENV HOME=/home/media-service \
    USER=media-service \
    LOGNAME=media-service \
    XDG_RUNTIME_DIR=/run/pipewire

COPY config/libcamera/configuration.yaml /etc/libcamera/configuration.yaml
COPY config/pipewire/ /etc/pipewire/pipewire.conf.d/
COPY config/wireplumber/ /etc/wireplumber/wireplumber.conf.d/
COPY --from=media-service-build /src/target/release/api /usr/local/bin/api
COPY --from=media-service-build /src/target/release/notifications /usr/local/bin/notifications
COPY --from=grpc-health-probe /ko-app/grpc-health-probe /usr/local/bin/grpc_health_probe
COPY scripts/entrypoint.sh /usr/local/bin/entrypoint.sh
COPY scripts/permissions-set-entrypoint.sh /usr/local/bin/permissions-set-entrypoint.sh
COPY LICENSE /usr/share/licenses/cairn/LICENSE
COPY THIRD-PARTY-DISCLAIMER.txt /THIRD-PARTY-DISCLAIMER.txt
COPY notices/ /usr/share/licenses/cairn/

RUN chmod +x /usr/local/bin/api /usr/local/bin/grpc_health_probe /usr/local/bin/notifications /usr/local/bin/entrypoint.sh /usr/local/bin/permissions-set-entrypoint.sh \
  && setcap cap_sys_nice=ep /usr/bin/pipewire \
  && setcap cap_sys_nice=ep /usr/bin/wireplumber \
  && ldconfig

HEALTHCHECK --interval=5s --timeout=6s --start-period=15s --retries=12 \
  CMD ["grpc_health_probe", "-addr=127.0.0.1:50051"]

USER media-service

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
