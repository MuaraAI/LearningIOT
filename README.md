# LearningIOT

Belajar cara sensor, mikrokontroler, dan kode bekerja bersama. Ikuti materi dan rakit rangkaian ESP32 atau Arduino di browser.

## Jalankan lokal

Butuh Rust 1.99 atau lebih baru. Tidak perlu PHP, Composer, npm, atau runtime Mora. `rust-toolchain.toml` mengunci channel `stable` agar Vercel memakai compiler yang cukup baru.

Di Windows tanpa Visual C++ build tools, pakai toolchain GNU:

```sh
rustup override set stable-x86_64-pc-windows-gnu
```

```sh
cargo run --locked
```

Buka <http://127.0.0.1:8080>. Server memakai `BELAJARIOT_ADDR` jika diisi. Jalankan `cargo test --locked` untuk pengujian.

- `routes/api.rs`: rute Laravel Rust.
- `src/simulator/`: interpreter sketch dan simulasi rangkaian.
- `resources/catalog/`: materi, komponen, dan proyek starter.
- `public/`: antarmuka HTML, CSS, dan JavaScript. `css/tokens.css` memuat palet hitam-putih, `css/ui.css` lapisan komponen.
- `api/backend.rs`: adapter Vercel untuk router Laravel yang sama.
- `database/`: skema dan kueri untuk galeri komunitas.

Draf pribadi tetap disimpan di browser. Berkas `data/saved_projects.json` dari server Mora lama, jika ada, tidak dihapus atau diimpor otomatis.

## Vercel Hobby

Gunakan preset **Other** dan root direktori repo. `vercel.json` menerbitkan `public/` sebagai aset statis dan meneruskan `/api/*` ke satu [Vercel Function dengan runtime Rust](https://vercel.com/docs/functions/runtimes/rust). Runtime ini masih beta dan tersedia di Hobby untuk penggunaan personal/nonkomersial, sesuai kuota.

Jalankan `vercel deploy` untuk membuat Preview. Cek `/api/health`, `/api/projects`, dan tombol Jalankan di simulator pada URL Preview. Dari Windows, kirim source dan biarkan Vercel membangun; jangan gunakan `--prebuilt`.

Materi dan simulator tidak memerlukan database. Untuk galeri publik, isi `DATABASE_URL` dengan koneksi Neon pada environment Vercel yang diperlukan. Lihat [panduan galeri](docs/community.md) untuk menyiapkan skema database baru.