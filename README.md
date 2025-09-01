# mini-query-site-rs

An interactive CLI for searching the most popular search engines, using `site` plus a `key_word` as search operators.

_This project was created as a practice exercise for a lab in the "Seguridad informática" class._

![showcase](./repo/demo.gif)

## Run the project

```sh
cargo run
```

## Build from source

Run the following command:

```sh
cargo build --release
```

This will produce an executable file at `target/release/mini-query-site-rs` that you can copy to a directory in your `$PATH`.

## Crates used

- [inquire](docs.rs/inquire)
- [webbrowser](https://docs.rs/webbrowser/latest/webbrowser/)
