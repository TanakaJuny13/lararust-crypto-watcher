FROM oven/bun:1.4.5 AS assets
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources resources
COPY public public
RUN bun run build

FROM rust:1.100-trixie AS binary
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo .cargo
COPY src src
COPY database database
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/my-lararust /usr/local/bin/my-lararust

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home app
WORKDIR /app
COPY --from=binary /usr/local/bin/my-lararust /usr/local/bin/my-lararust
COPY --from=assets /app/public public
COPY resources/views resources/views
COPY --chown=app:app storage storage
USER app
ENV APP_BASE_PATH=/app SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["sh", "-c", "my-lararust migrate --force && exec my-lararust"]
