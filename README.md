<div align="center">

<img src="assets/logo.png" width="128" alt="Logo Hencut">

# Hencut

**Editor video open source untuk Android dan Windows, ditulis dengan Rust.**

[![Rilis](https://img.shields.io/github/v/release/0xhendra/cucut?label=rilis)](https://github.com/0xhendra/cucut/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/0xhendra/cucut/rilis.yml?branch=main&label=build)](https://github.com/0xhendra/cucut/actions/workflows/rilis.yml)
[![Lisensi](https://img.shields.io/github/license/0xhendra/cucut?label=lisensi)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Android%20%7C%20Windows-0969DA)
![Rust](https://img.shields.io/badge/rust-2024-F46623?logo=rust&logoColor=white)

[Unduh](#unduh) · [Fitur](#fitur) · [Instalasi](#instalasi) · [Build](#build-dari-sumber) · [Kontribusi](#kontribusi) · [Lisensi](#lisensi)

</div>

## Tentang

Hencut adalah editor video untuk konten pendek maupun panjang. Editing dan ekspor berjalan di perangkat sendiri, tanpa watermark dan tanpa wajib membuat akun.

## Unduh

| Platform | Berkas | Kebutuhan |
|---|---|---|
| Android | [Hencut.apk](https://github.com/0xhendra/cucut/releases/latest/download/Hencut.apk) | Android 10+, arm64, ruang kosong minimal 1 GB |
| Windows | [Hencut-Setup.exe](https://github.com/0xhendra/cucut/releases/latest/download/Hencut-Setup.exe) | Windows 64-bit |

## Fitur

| Kategori | Kemampuan |
|---|---|
| Editing | Timeline banyak trek, kurva kecepatan, keyframe, pelacakan objek, edit video lewat teks |
| Visual | 120 efek, 118 filter, 106 transisi, roda warna, HSL, kurva, LUT `.cube` |
| Subtitle | Ucapan menjadi teks, 52 gaya caption, impor dan ekspor SRT |
| Potret | Hapus latar, retouch wajah, bingkai otomatis |
| Audio | 72 musik, 71 efek suara, rekam suara, teks menjadi suara |
| Ekspor | 480p sampai 8K, MP4 atau MOV, H.264 atau HEVC |

## Instalasi

**Android**
1. Unduh `Hencut.apk`.
2. Buka berkasnya, lalu izinkan pemasangan dari sumber tersebut.
3. Bila versi lama sudah terpasang dan pembaruan ditolak, simpan hasil editanmu, hapus versi lama, lalu pasang lagi.

**Windows**
1. Unduh `Hencut-Setup.exe` dan jalankan.
2. Installer belum memakai sertifikat penerbit, sehingga SmartScreen dapat menampilkan peringatan.

## Penggunaan

1. Buat proyek (**Video baru** di HP, **Buat proyek** di komputer) lalu masukkan media.
2. Potong dan susun klip di timeline.
3. Tambahkan teks, musik, filter, atau transisi.
4. Tekan **Ekspor**.

## Privasi

Video diproses di perangkatmu. Internet dipakai untuk mengunduh model subtitle dan suara daring, serta untuk fitur cloud bila kamu mengaktifkannya.

## Teknologi

[Rust](https://www.rust-lang.org) · [egui](https://github.com/emilk/egui) · [wgpu](https://wgpu.rs) · [FFmpeg](https://ffmpeg.org) · [whisper.cpp](https://github.com/ggml-org/whisper.cpp)

## Build dari sumber

Build resmi dijalankan oleh [GitHub Actions](.github/workflows/rilis.yml). Bahan besar (FFmpeg, whisper, model) diunduh saat build.

## Struktur proyek

| Folder | Isi |
|---|---|
| `src/` | Kode aplikasi |
| `android/` | Bagian khusus Android |
| `installer/` | Installer Windows |
| `alat/` | Skrip pembantu build |
| `assets/` | Logo dan berkas tertanam |
| `tests/` | Pengujian |

## Kontribusi

Laporan bug dan pull request diterima. Baca [CONTRIBUTING.md](CONTRIBUTING.md).

## Lisensi

Dirilis dengan [GPL-3.0](LICENSE). Hencut merupakan turunan dari [CanCut](https://github.com/thumanggors/cancut), © 2026 Vexana Digital, dengan perubahan nama, logo, fitur, dan proses build.

Komponen pihak ketiga tercantum di [LISENSI.md](LISENSI.md). Kode sumber FFmpeg tersedia di [rilis sumber FFmpeg](https://github.com/thumanggors/cancut/releases/tag/sumber-ffmpeg-n8.1.4-9.1).
