[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 22](./materi.md) · [➡️ Materi Bab 23](../23-testing-lanjutan-dan-async-ekosistem/materi.md)

# 📝 Soal Latihan Bab 22: Networking `std::net`, Web API, SQL & Logging

**Daftar Progres:**
- [ ] Soal 1 — Mini HTTP Response Sederhana dengan `TcpListener` (`🟡 Menengah`)
- [ ] Soal 2 — Echo Server Multi-Client Lokal dengan `TcpListener` (`🟡 Menengah–Susah`)
- [ ] Soal 3 — Merancang Endpoint JSON `axum` (`🟡 Menengah`, proyek Cargo)

---

## Soal 1 (`🟡 Menengah`) — Mini HTTP Server 1-Request dengan `std::net`

Buat program Rust murni *standard library* yang membuka `TcpListener` pada `"127.0.0.1:0"`, lalu ketika ada koneksi masuk (dari `TcpStream::connect` di client uji), server membaca request singkat dan membalas respons HTTP/1.1 valid:
```text
HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nHalo Rust!
```
Lalu client membaca dan mencetak respons HTTP tersebut!

<details><summary>💡 Petunjuk</summary>

Jangan lupa memanggil `stream.flush()` atau menutup koneksi server setelah `write_all` agar `client.read_to_string(...)` tahu data sudah selesai dan tidak menunggu selamanya.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;

    let server = thread::spawn(move || -> std::io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        let mut req_buf = [0u8; 256];
        let _ = stream.read(&mut req_buf)?;

        let body = "Halo Rust!";
        let respon = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(respon.as_bytes())?;
        stream.flush()?;
        Ok(())
    });

    let mut client = TcpStream::connect(addr)?;
    client.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    let mut respon = String::new();
    client.read_to_string(&mut respon)?;
    println!("Respons HTTP diterima:\n{respon}");

    server.join().unwrap()?;
    Ok(())
}
```
</details>

---

## Soal 2 (`🟡 Menengah–Susah`) — Server Ping-Pong Berulang dengan `thread::spawn`

Buat server TCP lokal di `"127.0.0.1:0"` yang melayani 2 pesan berturut-turut (`"PING 1"` dan `"PING 2"`), membalas `"PONG 1"` dan `"PONG 2"`, memakai `BufReader::read_line` per baris (`\n`).

<details><summary>💡 Petunjuk</summary>

Bungkus `TcpStream` dengan `BufReader::new(stream.try_clone()?)` agar bisa membaca dengan `.read_line()` sekaligus tetap menulis ke `stream` asli.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;

    let server = thread::spawn(move || -> std::io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        let reader = BufReader::new(stream.try_clone()?);
        for baris in reader.lines() {
            let teks = baris?;
            let balasan = teks.replace("PING", "PONG");
            writeln!(stream, "{balasan}")?;
        }
        Ok(())
    });

    let client = TcpStream::connect(addr)?;
    let mut writer = client.try_clone()?;
    let mut reader = BufReader::new(client);

    for i in 1..=2 {
        writeln!(writer, "PING {i}")?;
        let mut out = String::new();
        reader.read_line(&mut out)?;
        println!("Client dapat: {}", out.trim());
    }
    drop(writer); // Tutup write side agar loop server berhenti rapi
    drop(reader);

    server.join().unwrap()?;
    Ok(())
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Latihan Mandiri `axum` + `tracing` (Di Proyek Cargo Terpisah)

Di proyek Cargo baru (`cargo new api_sederhana`), pasang crate berikut:
```bash
cargo add axum tokio --features tokio/full
cargo add serde --features serde/derive
cargo add tracing tracing-subscriber
```
Lalu buat 2 endpoint:
1. `GET /health` -> mengembalikan JSON `{"status": "ok"}`
2. `POST /sapa` -> menerima `{"nama": "Budi"}` dan mengembalikan `{"pesan": "Halo, Budi!"}`.

<details><summary>💡 Petunjuk</summary>

Gunakan `#[derive(Deserialize)] struct InputSapa { nama: String }` dan `#[derive(Serialize)] struct OutputSapa { pesan: String }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust,ignore
use axum::{routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Serialize)]
struct Health { status: &'static str }

#[derive(Deserialize)]
struct InputSapa { nama: String }

#[derive(Serialize)]
struct OutputSapa { pesan: String }

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn sapa(Json(input): Json<InputSapa>) -> Json<OutputSapa> {
    info!(nama = %input.nama, "Menyapa user");
    Json(OutputSapa {
        pesan: format!("Halo, {}!", input.nama),
    })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = Router::new()
        .route("/health", get(health))
        .route("/sapa", post(sapa));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    info!("Server berjalan di http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
```
</details>
