# AutoClicker - Çift Tuş

Windows için Rust ile geliştirilmiş, iki bağımsız mouse clicker worker'ı içeren otomatik tıklama uygulaması.

## Özellikler

- **Çift Bağımsız Clicker**: Sol ve sağ tık için ayrı worker'lar
- **Mouse Yan Tuşları Desteği**: XButton1 (sol tık) ve XButton2 (sağ tık) ile kontrol
- **Ayarlanabilir CPS**: 1-100 tık/saniye arası
- **Basma Sıklığı (Duty Cycle)**: Her tıkta basılı kalma süresi (%)
- **Scroll Edilebilir UI**: egui/eframe ile modern arayüz
- **Low-Level Mouse Hook**: Windows API ile güvenilir tuş algılama

## Kurulum

### Gereksinimler
- Rust toolchain (stable-x86_64-pc-windows-gnu)
- MinGW-w64 (GNU toolchain için)

### Derleme

```powershell
# MinGW PATH'e ekle
$env:PATH = "C:\Users\alim\AppData\Local\mingw64\mingw64\bin;" + $env:PATH

# Release build
cargo build --release

# Executable'ı kopyala
Copy-Item "target\release\autoclicker.exe" -Destination "AutoClicker.exe" -Force
```

### Çalıştırma

```powershell
.\AutoClicker.exe
```

## Kullanım

1. **SOL TIK** bölümünde:
   - CPS slider'ını ayarlayın (1-100)
   - Basma sıklığını ayarlayın (%1-100)
   - BAŞLAT butonuna tıklayın veya XButton1'e basın

2. **SAĞ TIK** bölümünde:
   - CPS slider'ını ayarlayın (1-100)
   - Basma sıklığını ayarlayın (%1-100)
   - BAŞLAT butonuna tıklayın veya XButton2'e basın

3. **Mouse Yan Tuşları**:
   - **XButton1** (geri tuşu) → Sol tık başlat/durdur
   - **XButton2** (ileri tuşu) → Sağ tık başlat/durdur

## Mimari Şeması (Architecture Diagram)

```
┌─────────────────────────────────────────────────────────────┐
│                        AutoClicker                          │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                    main.rs (UI)                      │  │
│  │  - egui/eframe arayüzü                               │  │
│  │  - Mouse hotkey event dinleme                        │  │
│  │  - CPS/Duty cycle ayarları                           │  │
│  └────────────────────┬─────────────────────────────────┘  │
│                       │                                     │
│         ┌─────────────┴─────────────┐                      │
│         │                           │                      │
│  ┌──────▼────────┐        ┌────────▼────────┐             │
│  │  Settings     │        │  Settings2      │             │
│  │  (Sol Tık)    │        │  (Sağ Tık)      │             │
│  │  - cps_x10    │        │  - cps_x10      │             │
│  │  - duty       │        │  - duty         │             │
│  │  - button=0   │        │  - button=1     │             │
│  │  - running    │        │  - running      │             │
│  │  - clicks     │        │  - clicks       │             │
│  └──────┬────────┘        └────────┬────────┘             │
│         │                           │                      │
│  ┌──────▼────────┐        ┌────────▼────────┐             │
│  │ spawn_worker  │        │ spawn_worker2   │             │
│  │ (Thread 1)    │        │ (Thread 2)      │             │
│  │ - SendInput   │        │ - SendInput     │             │
│  │ - Timing      │        │ - Timing        │             │
│  └──────┬────────┘        └────────┬────────┘             │
│         │                           │                      │
│         └─────────────┬─────────────┘                      │
│                       │                                     │
│  ┌────────────────────▼─────────────────────────────────┐  │
│  │              mouse_hotkey.rs                        │  │
│  │  - SetWindowsHookEx (WH_MOUSE_LL)                   │  │
│  │  - WM_XBUTTONDOWN yakalama                          │  │
│  │  - XBUTTON1/XBUTTON2 algılama                       │  │
│  │  - Message pump (GetMessageW)                       │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## Akış Şeması (Flowchart)

```
┌─────────────────────┐
│   Uygulama Başlar   │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  UI Oluşturulur     │
│  (egui/eframe)      │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  Mouse Hook Kurulur │
│  (WH_MOUSE_LL)      │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  Clicker Worker'lar │
│  Başlatılır (2 thread)│
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│   Event Döngüsü     │◄──────────────┐
│  (Her Frame'de)     │               │
└──────────┬──────────┘               │
           │                           │
           ▼                           │
┌─────────────────────┐               │
│ Mouse Event Kontrol │               │
│   (try_recv)        │               │
└──────────┬──────────┘               │
           │                           │
           ▼                           │
    ┌──────▼──────┐                   │
    │ Event Var mı?│                  │
    └──────┬───────┘                   │
           │                           │
     Yes ──┴── No                     │
      │         │                      │
      ▼         │                      │
┌──────────┐    │                      │
│ XButton? │    │                      │
└────┬─────┘    │                      │
     │          │                      │
  ┌──▼──┐   ┌──▼──┐                   │
  │ X1  │   │ X2  │                   │
  └──┬──┘   └──┬──┘                   │
     │         │                      │
     ▼         ▼                      │
┌─────────┐ ┌─────────┐              │
│toggle1()│ │toggle2()│              │
│(Sol Tık)│ │(Sağ Tık)│              │
└────┬────┘ └────┬────┘              │
     │           │                   │
     └─────┬─────┘                   │
           │                         │
           ▼                         │
┌─────────────────────┐             │
│  Settings Güncelle  │             │
│  (CPS, Duty)        │             │
└──────────┬──────────┘             │
           │                         │
           ▼                         │
┌─────────────────────┐             │
│   UI Çizimi         │             │
│  (ScrollArea)       │             │
└──────────┬──────────┘             │
           │                         │
           └─────────────────────────┘
           
           
┌─────────────────────┐
│  Clicker Worker     │
│  (Her Thread)       │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  running == true?   │──No──► Sleep(5ms) ──┐
└──────────┬──────────┘                     │
           │Yes                             │
           ▼                                │
┌─────────────────────┐                     │
│  CPS Hesapla        │                     │
│  interval_ms =      │                     │
│  1000 / cps         │                     │
└──────────┬──────────┘                     │
           │                                │
           ▼                                │
┌─────────────────────┐                     │
│  Duty Cycle Hesapla │                     │
│  hold_ms =          │                     │
│  interval * duty    │                     │
└──────────┬──────────┘                     │
           │                                │
           ▼                                │
┌─────────────────────┐                     │
│  send(button, true) │                     │
│  clicks++           │                     │
└──────────┬──────────┘                     │
           │                                │
           ▼                                │
┌─────────────────────┐                     │
│  wait_until(hold)   │                     │
└──────────┬──────────┘                     │
           │                                │
           ▼                                │
┌─────────────────────┐                     │
│  send(button, false)│                     │
└──────────┬──────────┘                     │
           │                                │
           ▼                                │
┌─────────────────────┐                     │
│  wait_until(rest)   │                     │
└──────────┬──────────┘                     │
           │                                │
           └────────────────────────────────┘
```

## Teknolojiler

- **Rust**: Programlama dili
- **egui/eframe**: GUI framework
- **windows-sys**: Windows API bindings
- **SendInput**: Mouse tıklama için Win32 API
- **SetWindowsHookEx**: Low-level mouse hook
- **timeBeginPeriod**: Yüksek çözünürlüklü zamanlama

## Dosya Yapısı

```
autoclicker/
├── src/
│   ├── main.rs           # Ana uygulama ve UI
│   ├── clicker.rs        # Clicker worker'ları ve SendInput
│   └── mouse_hotkey.rs   # Mouse hook ve event dinleme
├── tests/
│   ├── unit_tests.rs     # Unit testler (13 test)
│   └── integration_tests.rs # Integration testler (10 test)
├── benches/
│   └── performance_benchmarks.rs # Performans benchmark'ları (10 bench)
├── docs/
│   ├── ARCHITECTURE.md   # Mimari dokümantasyon
│   ├── API.md            # API referansı
│   ├── USER_GUIDE.md     # Kullanım kılavuzu
│   ├── DEVELOPMENT.md    # Geliştirme rehberi
│   └── TESTING.md        # Test kılavuzu
├── Cargo.toml            # Bağımlılıklar
├── run_tests.ps1         # Test script'i
└── README.md             # Bu dosya
```

## Testler

Proje kapsamlı bir test suite içerir:

```powershell
# Tüm testleri çalıştır
.\run_tests.ps1

# Veya belirli test kategorilerini çalıştır
cargo test --test unit_tests
cargo test --test integration_tests

# Benchmark'ları çalıştır
cargo bench
```

Detaylı bilgi için [Test Kılavuzu](docs/TESTING.md) sayfasına bakın.

## Bilinen Sorunlar

- Bazı mouse'larda XButton event'leri gönderilmeyebilir
- High DPI ekranlarda UI ölçeklenebilirliği sınırlı

## Lisans

MIT License

## Katkıda Bulunma

Pull request'ler memnuniyetle karşılanır. Büyük değişiklikler için lütfen önce bir issue açın.
