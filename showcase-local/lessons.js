// JavaScript ES module: lessons.js, Indonesian beginner IoT curriculum for the browser.
export const lessons = [
  {
    id:'iot', title:'Apa itu IoT?', district:'Pos pengantar', pin:5,
    intro:'IoT (Internet of Things) adalah perangkat fisik yang bertukar data lewat jaringan. Mulai dari satu contoh: lampu jalan yang bisa melaporkan kondisinya.',
    steps:[['Kenali perangkatnya','Bayangkan satu lampu jalan. Sensor cahaya membaca lingkungan, papan pengendali mengolah bacaan, dan lampu adalah keluaran yang dikendalikan.'],['Ikuti datanya','Saat gelap, sensor mengirim bacaan ke papan. Papan memutuskan lampu menyala. Lewat jaringan, papan juga bisa melaporkan statusnya ke dasbor.'],['Bedakan otomatis dan terhubung','Lampu yang menyala otomatis tanpa bertukar data lewat jaringan tetap sistem otomatis. Saat lampu melaporkan statusnya lewat jaringan, ia menjadi bagian dari sistem IoT.']],
    quiz:['Mana contoh sistem IoT?', ['Lampu menyala lewat sakelar biasa.','Lampu mengirim statusnya ke dasbor lewat jaringan.','Lampu menyala saat gelap tanpa koneksi.'],1,'Kuncinya adalah perangkat fisik bertukar data lewat jaringan.']
  },
  {
    id:'board', title:'Kenali ESP32', district:'Lab perangkat', pin:1,
    intro:'ESP32 adalah mikrokontroler: komputer kecil yang menjalankan program untuk membaca masukan, mengatur keluaran, dan berkomunikasi lewat jaringan.',
    steps:[['Cari jalur daya','Pada papan ESP32 DevKit, cari pin 3V3 dan GND. 3V3 menyediakan tegangan 3,3 volt dan GND menjadi referensi bagi semua komponen dalam rangkaian.'],['Kenali GPIO','GPIO adalah pin yang bisa diprogram sebagai masukan atau keluaran. Untuk latihan berikutnya kita pakai GPIO 23 sebagai keluaran pada ESP32 DevKit berbasis ESP32 klasik. Cek label karena model papan bisa berbeda.'],['Mulai tanpa perangkat','Untuk menyambungkan rangkaian fisik, cabut USB dulu. Di jalur ini, kamu bisa memahami keluaran dan membaca sensor lewat simulasi di browser tanpa menyiapkan perangkat.']],
    quiz:['Untuk menyalakan LED, GPIO diatur sebagai apa?', ['Masukan (INPUT).','Keluaran (OUTPUT).','Sumber jaringan Wi-Fi.'],1,'Program menentukan keadaan LED lewat pin yang diatur sebagai OUTPUT.']
  },
  {
    id:'blink', title:'Nyalakan LED', district:'Lab rangkaian', pin:17,
    intro:'Latihan pertama: buat LED berkedip, lalu ubah jedanya dan amati hasilnya.',
    steps:[['Rangkai jalur LED','Hubungkan GPIO 23 → resistor 330 Ω → kaki panjang LED (anoda). Hubungkan kaki pendek LED (katoda) ke GND. Resistor membatasi arus.'],['Baca programnya','setup() dijalankan sekali untuk mengatur pin. loop() berulang: HIGH menyalakan LED, lalu LOW mematikannya. delay() menentukan waktu tunggu pada setiap keadaan.'],['Coba dua jeda','Jalankan simulasi dengan jeda 500 ms, lalu ubah ke 250 ms. Jeda ini berlaku untuk fase menyala dan fase mati, jadi satu kedipan penuh butuh dua kali nilai jeda.']],
    lab:'blink', quiz:['Jika jedanya 250 ms pada setiap fase, berapa lama satu siklus?', ['250 ms.','500 ms.','1.000 ms.'],1,'250 ms menyala + 250 ms mati = 500 ms per siklus.']
  },
  {
    id:'sensor', title:'Baca sensor cahaya', district:'Taman sensor', pin:7,
    intro:'Perangkat perlu data untuk tahu kapan lampu harus menyala. Di pos ini kamu membaca cahaya sebagai angka.',
    steps:[['Susun pembagi tegangan','Contoh ESP32 klasik: hubungkan 3V3 → LDR → titik tengah → resistor 10 kΩ → GND. Hubungkan titik tengah ke GPIO 34 (masukan ADC1). Saat makin terang, resistansi LDR turun dan tegangan di titik tengah naik.'],['Ubah volt menjadi angka','ADC (analog-to-digital converter) mengubah tegangan menjadi angka yang bisa dibaca program lewat analogRead(34). Simulasi di bawah memakai rentang 0–4095; ini bukan nilai lux atau hasil kalibrasi sensor fisik.'],['Terapkan ambang','Geser cahaya ke bawah 40%. Aturan simulasi menyalakan lampu saat gelap. Pada rangkaian nyata, ukur kondisi terang dan gelap di lokasi sebelum menentukan ambang.']],
    lab:'sensor', quiz:['Kenapa ambang cahaya di perangkat nyata perlu diuji di lokasi?', ['Bacaan bisa berbeda menurut komponen dan kondisi cahaya.','Nilai ADC selalu sama dengan lux.','Angka ADC selalu sama di semua rangkaian.'],0,'Kalibrasi sederhana dimulai dengan mengukur bacaan pada keadaan yang benar-benar ingin kamu bedakan.']
  },
  {
    id:'wifi', title:'Hubungkan ke Wi-Fi', district:'Menara jaringan', pin:4,
    intro:'Koneksi membuat ESP32 bisa berkomunikasi. Berhasil masuk Wi-Fi belum berarti data sampai ke dasbor.',
    steps:[['Siapkan jaringan','ESP32 klasik memakai jaringan 2,4 GHz. Siapkan nama jaringan (SSID) dan sandi. Contoh kode memakai placeholder; jangan masukkan sandi asli ke kode yang dibagikan.'],['Tunggu alamat IP','WiFi.begin() memulai koneksi. Cek WiFi.status(); setelah WL_CONNECTED, gunakan WiFi.localIP() untuk melihat alamat IP lokal.'],['Uji saat gagal','Coba pikirkan apa yang terjadi jika sandi salah. Program sebaiknya berhenti menunggu setelah batas waktu dan tetap menjalankan fungsi lokal. Contoh di bawah membatasi waktu tunggu hingga 10 detik.']],
    code:'#include <WiFi.h>\n\nvoid setup() {\n  Serial.begin(115200);\n  WiFi.begin("NAMA_WIFI", "SANDI_WIFI");\n  unsigned long mulai = millis();\n  while (WiFi.status() != WL_CONNECTED && millis() - mulai < 10000) {\n    delay(250);\n  }\n  if (WiFi.status() == WL_CONNECTED) Serial.println(WiFi.localIP());\n  else Serial.println("Wi-Fi belum terhubung");\n}\n\nvoid loop() {\n  // Pembacaan sensor lokal bisa berjalan di sini.\n}',
    quiz:['Apa yang dibuktikan oleh munculnya IP lokal?', ['Pesan MQTT sudah masuk dasbor.','ESP32 telah terhubung dan punya alamat pada jaringan lokal.','Sensor sudah dikalibrasi.'],1,'Pengiriman data adalah langkah terpisah dari mendapatkan koneksi Wi-Fi.']
  },
  {
    id:'mqtt', title:'Kirim data lewat MQTT', district:'Pusat data', pin:12,
    intro:'MQTT membawa pesan dari pengirim (publisher) ke penerima (subscriber) lewat perantara yang disebut broker.',
    steps:[['Tentukan topik','Pakai kota/lampu-01/cahaya untuk menamai aliran data cahaya lampu 01. Topik adalah alamat pesan, bukan isi pesannya.'],['Susun isi pesan','Kirim misalnya {"adc": 1260, "lampu": "nyala"}. Gunakan nama dan tipe data yang konsisten agar penerima bisa memahami setiap pesan.'],['Cocokkan topik','Di latihan, ganti topik langganan lalu terbitkan pesan yang sama. Dalam demo satu topik ini, pesan hanya muncul jika topik langganan cocok. Simulasi berjalan di browser tanpa broker sungguhan.']],
    lab:'mqtt',quiz:['Siapa yang meneruskan pesan MQTT ke subscriber?', ['Sensor.','Broker.','Resistor.'],1,'Publisher mengirim ke broker. Broker meneruskan pesan sesuai langganan subscriber.']
  },
  {
    id:'project', title:'Proyek lampu jalan pintar', district:'Jalur proyek', pin:16,
    intro:'Gabungkan lampu, sensor, dan jaringan menjadi satu rancangan. Targetnya: lampu bekerja sendiri, sementara dasbor menerima statusnya.',
    steps:[['Rancang alurnya','Sensor masuk lewat GPIO 34. Papan membaca angka, membandingkannya dengan ambang gelap, lalu mengatur LED lewat GPIO 23. Buat alur ini bekerja sebelum menambah jaringan.'],['Tambahkan pelaporan','Saat Wi-Fi dan MQTT siap, kirim nilai sensor serta status lampu, misalnya setiap 5 detik. Gunakan millis() untuk jadwal kirim agar pembacaan sensor tidak ikut tertunda.'],['Uji tiga keadaan','Terang: lampu mati. Gelap: lampu menyala. Jaringan putus: lampu tetap merespons cahaya walaupun status tidak terkirim. Simulasi ini menunjukkan ketiga keadaan tersebut.']],
    lab:'project',quiz:['Apa yang seharusnya terjadi saat Wi-Fi putus di malam hari?', ['Lampu tetap mengikuti sensor, tetapi laporan tidak terkirim.','Lampu wajib mati sampai Wi-Fi pulih.','Sensor berhenti membaca cahaya.'],0,'Keputusan untuk menyalakan lampu dibuat di ESP32. Koneksi hanya dibutuhkan untuk melaporkan data.']
  }
];