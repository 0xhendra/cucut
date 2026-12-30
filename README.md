<p align="center">
  <img src="assets/logo.png" width="140" alt="Logo Cucut">
</p>

<h1 align="center">Cucut</h1>

<p align="center">
  <b>Editor video open source untuk Android dan Windows, ditulis dengan Rust.</b><br>
  Tanpa watermark · Tanpa wajib punya akun · Diproses di perangkat sendiri
</p>

<p align="center">
  <a href="#-unduh">Unduh</a> ·
  <a href="#-fitur">Fitur</a> ·
  <a href="#-kebutuhan-perangkat">Kebutuhan</a> ·
  <a href="#-cara-pakai">Cara pakai</a> ·
  <a href="#-privasi">Privasi</a> ·
  <a href="#-teknologi">Teknologi</a> ·
  <a href="#-lisensi-dan-kredit">Lisensi</a>
</p>

---

## 📖 Tentang

Cucut adalah editor video untuk membuat konten pendek maupun panjang: memotong klip, menambah teks, musik, efek, transisi, sampai subtitle otomatis. Cucut merupakan turunan dari proyek [CanCut](https://github.com/thumanggors/cancut).

## ✨ Fitur

| Kategori | Kemampuan |
|---|---|
| ✂️ **Editing** | Timeline banyak trek, kurva kecepatan, keyframe, pelacakan objek, edit video lewat teks |
| 🎨 **Tampilan** | 120 efek, 118 filter, 106 transisi, roda warna, HSL, kurva, LUT `.cube` |
| 💬 **Subtitle** | Ucapan menjadi teks, 52 gaya caption, impor dan ekspor SRT |
| 🧍 **Objek orang** | Hapus latar tanpa layar hijau, retouch wajah, bingkai otomatis |
| 🎵 **Audio** | 72 musik, 71 efek suara, rekam suara, teks menjadi suara |
| 🤖 **Agent AI** | Tulis ide video, lalu AI pilihanmu menyusun potongan awal |
| 📤 **Ekspor** | 480p sampai 8K, MP4 atau MOV, H.264 atau HEVC |

## 📦 Unduh

| Platform | Unduh |
|---|---|
| 🤖 Android | [**Cucut.apk**](https://github.com/0xhendra/cucut/releases/latest/download/Cucut.apk) |
| 🪟 Windows | [**Cucut-Setup.exe**](https://github.com/0xhendra/cucut/releases/latest/download/Cucut-Setup.exe) |

Semua versi ada di [halaman Releases](https://github.com/0xhendra/cucut/releases). Installer Windows belum memakai sertifikat penerbit, jadi SmartScreen bisa menampilkan peringatan.

## 📱 Kebutuhan perangkat

| Platform | Kebutuhan |
|---|---|
| Android | Android 10 ke atas, prosesor 64-bit (arm64) |
| Windows | Windows 64-bit |

Versi iOS, macOS, dan Linux belum tersedia. Kemampuan ekspor resolusi tinggi bergantung pada spesifikasi perangkat.

## 🚀 Cara pakai

1. Pasang lalu buka **Cucut**.
2. Buat proyek baru (**Video baru** di HP, **Buat proyek** di komputer) dan masukkan video.
3. Edit di timeline: potong, susun, tambahkan teks, musik, atau efek.
4. Tekan **Ekspor**, pilih resolusi dan format, lalu simpan.

## 🔒 Privasi

- Editing, ekspor, subtitle otomatis, dan hapus latar diproses di perangkatmu.
- Model suara Whisper diunduh dari internet saat subtitle otomatis dipakai.
- Agent AI bersifat opsional. Bila dipakai, data yang kamu izinkan dikirim ke layanan AI pilihanmu (Claude, OpenAI, Gemini, OpenRouter, atau server lokal).

## 🧩 Teknologi

| Komponen | Peran |
|---|---|
| [Rust](https://www.rust-lang.org) | Bahasa utama |
| [egui](https://github.com/emilk/egui) | Antarmuka |
| [wgpu](https://wgpu.rs) | Efek, filter, dan transisi lewat GPU |
| [FFmpeg](https://ffmpeg.org) | Membaca dan menulis video |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp) | Mengubah ucapan menjadi teks |

Catatan teknis ada di [docs/PENGEMBANGAN.md](docs/PENGEMBANGAN.md).

## ❓ Tanya jawab

**Apakah hasil ekspor diberi watermark?**
Tidak.

**Apakah harus membuat akun?**
Tidak.

**Apakah terkait dengan CapCut?**
Tidak. Cucut tidak berafiliasi dengan CapCut maupun ByteDance.

## 🤝 Masukan dan laporan bug

Sampaikan lewat [Issues](https://github.com/0xhendra/cucut/issues). Sertakan tipe perangkat, versi sistem operasi, dan langkah sampai masalahnya muncul.

## 📄 Lisensi dan kredit

Cucut dirilis dengan lisensi [GPL-3.0](LICENSE).

Cucut adalah versi ubahan dari [CanCut](https://github.com/thumanggors/cancut), © 2026 Vexana Digital. Perubahan sejak Desember 2026: nama dan logo, cara pembuatan APK, pembaruan otomatis dinonaktifkan, dan dokumentasi.

Komponen pihak ketiga memakai lisensi masing-masing, tercantum di [LISENSI.md](LISENSI.md). Kode sumber FFmpeg yang dipakai tersedia di [rilis sumber FFmpeg](https://github.com/thumanggors/cancut/releases/tag/sumber-ffmpeg-n8.1.4-9.1).
