
# Redis Lite (Rust) 🦀

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Tokio](https://img.shields.io/badge/tokio-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Redis](https://img.shields.io/badge/redis-%23DD0031.svg?style=for-the-badge&logo=redis&logoColor=white)

A lightweight, multithreaded Redis-compatible key-value store written in Rust.

This project implements the core **RESP (Redis Serialization Protocol)**, handles concurrent connections using **Tokio**, and ensures durability via an **Append-Only File (AOF)** persistence engine.

## 🚀 Features

- **In-Memory Storage:** Fast `HashMap` based key-value store.
- **Concurrency:** Handles multiple concurrent clients using Tokio's async task spawning.
- **Persistence (AOF):** Implements a Write-Ahead Log to save data to disk. Survives server crashes and restarts.
- **RESP Compatible:** Works with the standard `redis-cli`.
- **Thread Safety:** Uses `Arc<Mutex<..>>` for safe shared state management across async tasks.

## 🛠️ Architecture

### Data Persistence (AOF)
Unlike a standard in-memory cache, this server implements durability:
1.  **Write Path:** Every `SET` command is immediately appended to `logs.txt` using a buffered writer to minimize syscall overhead.
2.  **Recovery:** On startup, the server parses the `logs.txt` file (custom RESP parser) and replays the commands to restore the state.

### Concurrency Model
* Uses `Tokio` for an asynchronous event loop.
* Incoming TCP connections are spawned into separate lightweight tasks.
* State is shared using `Arc` (Atomic Reference Counting) and `Mutex` for thread-safe access.

## ⚡ Getting Started

### Prerequisites
* [Rust & Cargo](https://www.rust-lang.org/tools/install) installed.
* `redis-cli` (optional, for testing).

### Running the Server
```bash
git clone [https://github.com/Arjun-M-S/redis-starter-rust.git](https://github.com/Arjun-M-S/redis-starter-rust.git)
cd redis-starter-rust
cargo run

```

### connecting with Client

You can use the official Redis CLI or `netcat` to connect.

```bash
# In a separate terminal
redis-cli -p 6379

127.0.0.1:6379> SET language Rust
OK
127.0.0.1:6379> GET language
"Rust"

```

## 📚 Supported Commands

| Command | Description |
| --- | --- |
| `PING` | Returns `PONG`. Used to test connection health. |
| `SET key value` | Stores a key-value pair in memory and persists to disk. |
| `GET key` | Retrieves the value associated with a key. |

## 🔮 Roadmap

* [ ] Implement **LRU Eviction** for memory management.
* [ ] Add **TTL (Time-To-Live)** for key expiration.
* [ ] Implement **Sharding** to reduce Mutex contention.

## 📝 License

This project is open source and available under the [MIT License](https://www.google.com/search?q=LICENSE).
