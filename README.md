# Excalibur Control Center (Rust)

[![Windows CI](https://github.com/qazryo/excalibur-control-center-rust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/qazryo/excalibur-control-center-rust/actions/workflows/ci.yml)

Casper Excalibur G770 için Windows üzerinde çalışan, bağımsız bir Control Center başlangıç uygulaması. Koyu arayüzde performans modu ve üç bölgeli klavye RGB ayarlarını sunar.

## Özellikler

- Firmware üzerinden High Performance, Gaming ve Office modları
- Sol, orta ve sağ klavye bölgelerine ayrı RGB rengi
- Kapalı, sabit, döngü, nefes ve gökkuşağı efektleri
- Üç seviyeli parlaklık: kapalı, %50, %100
- Yalnızca G770 kimliği ve `ROOT\\WMI:RW_GMWMI` ACPI/WMI arayüzü algılandığında donanım komutu gönderir

## Derleme

Windows 10/11 x64 üzerinde Rust stable ve MSVC C++ Build Tools gereklidir.

```powershell
cargo build --release
```

Üretilen uygulama `target/release/excalibur-control-center.exe` konumundadır. Windows manifesti uygulamanın yönetici izni istemesini sağlar; ACPI/WMI firmware erişimi için bu gerekir.

GitHub'da `v*` etiketi yayımlandığında Windows x64 derlemesi otomatik hazırlanır ve exe sürüm dosyası olarak eklenir. `-beta` içeren etiketler ön sürüm olarak işaretlenir; `v1.1.0` kararlı sürümdür.

## Sınırlar

- Casper G770 firmware/WMI arayüzü hedeflenmiştir. Makine kimliği G770 değilse veya firmware arayüzü bulunamazsa donanım kontrolleri devre dışı kalır.
- G770 kılavuzu dört güç modu gösterir. Bu ilk Windows sürümünde G770'te doğrulanmış firmware değerleri olan üç mod sunuluyor; dördüncü modu BIOS/EC sürümü teyit edilmeden yazmıyoruz.
- Fan eğrisi, fan hızı, makro ve ekran kartı MUX kontrolü bu sürümde yoktur.
- Windows CI birim testlerini ve Windows x64 uygulama derlemesini başarıyla doğrular. G770 firmware/WMI davranışı bu CI ortamında sınanamaz; donanım davranışı G770 cihazında ayrıca doğrulanmalıdır.

## Lisans

MIT. Casper ile resmi bağlantısı yoktur.

