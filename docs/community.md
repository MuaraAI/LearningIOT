# Galeri komunitas

Galeri menggunakan tabel PostgreSQL `learningiot_projects` dan `learningiot_publish_quota` dari versi sebelumnya. Pertahankan `DATABASE_URL` yang sama agar proyek publik tetap tersedia. Materi, simulator, dan draf browser tetap berjalan tanpa koneksi database.

Untuk database baru, isi `DATABASE_URL` di `.env.local` atau environment shell. `DATABASE_URL_UNPOOLED`, jika ada, hanya digunakan untuk migrasi.

```sh
cargo run --locked -- migrate-community
```

Galeri membaca 12 ringkasan per halaman dan mengambil rangkaian lengkap saat dibuka. API publik hanya membuat snapshot, tanpa edit atau hapus. Nama penerbit adalah nama tampilan, bukan akun. Publikasi dibatasi lima snapshot per IP dan 40 untuk seluruh galeri per hari UTC. Kuota menyimpan hash harian, bukan IP mentah.