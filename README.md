# Redis Lite (Rust) 🦀

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Tokio](https://img.shields.io/badge/tokio-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Redis](https://img.shields.io/badge/redis-%23DD0031.svg?style=for-the-badge&logo=redis&logoColor=white)

A high-performance, multithreaded Redis-compatible key-value store written in Rust.

This project implements the core **RESP (Redis Serialization Protocol)**, handles concurrent connections using **Tokio**, and ensures durability via an **Append-Only File (AOF)** persistence engine.

## 🚀 Performance
Benchmarked using a custom Python script sending raw RESP commands over TCP.

| Metric | Result | Notes |
| :--- | :--- | :--- |
| **Throughput** | **~37,000 RPS** | Achieved with 2 concurrent clients. |
| **Latency** | **< 1ms** | Localhost loopback. |

*Note: Performance varies based on the AOF `flush` strategy. Strict disk flushing yields ~4k RPS, while OS-buffered writes yield ~37k RPS.*

## ⚡ Features

- **In-Memory Storage:** Fast `HashMap` based key-value store.
- **Concurrency:** Handles multiple concurrent clients using Tokio's async task spawning.
- **Persistence (AOF):** Implements a Write-Ahead Log to save data to disk. Survives server crashes and restarts.
- **RESP Compatible:** Works with the standard `redis-cli` and any Redis client.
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
cargo run --release

```

### Running the Benchmark

You can reproduce the performance numbers using the included script:

```bash
python3 benchmark.py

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

```