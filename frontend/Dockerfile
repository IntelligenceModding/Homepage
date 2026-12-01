FROM oven/bun:1.4.5-alpine AS build
WORKDIR /app

COPY package.json bun.lock ./
RUN --mount=type=cache,target=/root/.bun/install/cache \
    bun install --frozen-lockfile

COPY . .
RUN bun run type-check && bun run build-only

FROM joseluisq/static-web-server:2 AS runtime

COPY sws.toml /etc/sws.toml
COPY --from=build /app/dist /public

EXPOSE 80

CMD ["--config-file", "/etc/sws.toml"]
