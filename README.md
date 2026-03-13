## Rust setup and basic CRUD

**Install Rust**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```


```bash
source $HOME/.cargo/env
```

***Check Versions***

```bash
rustc --version
```

```bash
cargo --version
```


**Create a new project**

```bash
cargo <new_app>
```

```bash
cd <new_app>
```

***Add dependencies***

In Cargo.toml

```bash
[dependencies]
axum = "0.7"
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

**Run the server**

```bash
cargo run
```