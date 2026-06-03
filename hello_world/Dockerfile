FROM rust:1.91-alpine3.20 AS build

WORKDIR /app

COPY . .

RUN cargo b --release

FROM gcr.io/distroless/static-debian12 AS production

WORKDIR /app

COPY --from=build /app/target/release .

CMD ["./main"]