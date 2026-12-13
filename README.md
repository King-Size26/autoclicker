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

```mermaid
graph TB
    subgraph AutoClicker
        UI[main.rs - UI<br/>egui/eframe arayüzü<br/>Mouse hotkey event dinleme<br/>CPS/Duty cycle ayarları]
        
        subgraph Settings
            S1[Settings - Sol Tık<br/>cps_x10, duty<br/>button=0, running, clicks]
            S2[Settings2 - Sağ Tık<br/>cps_x10, duty<br/>button=1, running, clicks]
        end
        
        subgraph Workers
            W1[spawn_worker - Thread 1<br/>SendInput, Timing]
            W2[spawn_worker2 - Thread 2<br/>SendInput, Timing]
        end
        
        MH[mouse_hotkey.rs<br/>SetWindowsHookEx WH_MOUSE_LL<br/>WM_XBUTTONDOWN yakalama<br/>XBUTTON1/XBUTTON2 algılama<br/>Message pump GetMessageW]
    end
    
    UI --> S1
    UI --> S2
    S1 --> W1
    S2 --> W2
    MH --> UI
    
    style UI fill:#e1f5ff
    style S1 fill:#fff4e1
    style S2 fill:#fff4e1
    style W1 fill:#e8f5e9
    style W2 fill:#e8f5e9
    style MH fill:#fce4ec
```

## Akış Şeması (Flowchart)

### Ana Uygulama Akışı

```mermaid
flowchart TD
    Start([Uygulama Başlar]) --> UI[UI Oluşturulur<br/>egui/eframe]
    UI --> Hook[Mouse Hook Kurulur<br/>WH_MOUSE_LL]
    Hook --> Workers[Clicker Worker'lar<br/>Başlatılır 2 thread]
    Workers --> Loop[Event Döngüsü<br/>Her Frame'de]
    
    Loop --> Check{Mouse Event<br/>Kontrol try_recv}
    Check -->|Event Var| XButton{XButton?}
    Check -->|Event Yok| Render[UI Çizimi<br/>ScrollArea]
    
    XButton -->|X1| Toggle1[toggle1 - Sol Tık]
    XButton -->|X2| Toggle2[toggle2 - Sağ Tık]
    
    Toggle1 --> Update[Settings Güncelle<br/>CPS, Duty]
    Toggle2 --> Update
    
    Update --> Render
    Render --> Loop
    
    style Start fill:#e8f5e9
    style UI fill:#e1f5ff
    style Hook fill:#fff4e1
    style Workers fill:#fce4ec
    style Loop fill:#f3e5f5
```

### Clicker Worker Akışı

```mermaid
flowchart TD
    Start([Worker Başlar]) --> Check{running == true?}
    Check -->|No| Sleep[Sleep 5ms]
    Sleep --> Check
    
    Check -->|Yes| CPS[CPS Hesapla<br/>interval_ms = 1000 / cps]
    CPS --> Duty[Duty Cycle Hesapla<br/>hold_ms = interval * duty]
    
    Duty --> SendDown[send button, true<br/>clicks++]
    SendDown --> WaitHold[wait_until hold]
    
    WaitHold --> SendUp[send button, false]
    SendUp --> WaitRest[wait_until rest]
    
    WaitRest --> Check
    
    style Start fill:#e8f5e9
    style Check fill:#fff4e1
    style CPS fill:#e1f5ff
    style Duty fill:#e1f5ff
    style SendDown fill:#fce4ec
    style SendUp fill:#fce4ec
```

### Mouse Hook Akışı

```mermaid
flowchart TD
    Start([Hook Kurulur]) --> SetHook[SetWindowsHookEx<br/>WH_MOUSE_LL]
    SetHook --> Pump[Message Pump<br/>GetMessageW Loop]
    
    Pump --> Event{Mouse Event?}
    Event -->|WM_XBUTTONDOWN| CheckButton{XBUTTON1/XBUTTON2?}
    Event -->|Diğer| Pass[CallNextHookEx<br/>Event'i geçir]
    
    CheckButton -->|XBUTTON1| Send1[Send Event<br/>Sol Tık Toggle]
    CheckButton -->|XBUTTON2| Send2[Send Event<br/>Sağ Tık Toggle]
    CheckButton -->|Diğer| Pass
    
    Send1 --> Pump
    Send2 --> Pump
    Pass --> Pump
    
    style Start fill:#e8f5e9
    style SetHook fill:#fff4e1
    style Pump fill:#f3e5f5
    style Event fill:#fff4e1
    style CheckButton fill:#fff4e1
```

### Test Mimarisi

```mermaid
graph TB
    subgraph TestSuite[Test Suite - 54 Test]
        UT[Unit Tests<br/>13 test<br/>CPS, Duty, Timing]
        IT[Integration Tests<br/>10 test<br/>Worker lifecycle, Concurrency]
        E2E[E2E Tests<br/>8 test<br/>Complete workflows]
        SEC[Security Tests<br/>11 test<br/>Validation, Race conditions]
        LS[Load/Stress Tests<br/>8 test<br/>High CPS, Multiple workers]
        PB[Property-Based Tests<br/>4 test<br/>Range validation]
    end
    
    subgraph Benchmarks[Benchmarks - 10]
        BM[Performance Benchmarks<br/>CPS calculation<br/>Atomic operations<br/>Thread spawn]
    end
    
    UT --> IT
    IT --> E2E
    E2E --> SEC
    SEC --> LS
    
    style UT fill:#e1f5ff
    style IT fill:#fff4e1
    style E2E fill:#e8f5e9
    style SEC fill:#fce4ec
    style LS fill:#f3e5f5
    style PB fill:#fff9c4
    style BM fill:#e0e0e0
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
│   ├── integration_tests.rs # Integration testler (10 test)
│   ├── e2e_tests.rs      # E2E testler (8 test)
│   ├── security_tests.rs # Security testler (11 test)
│   └── load_stress_tests.rs # Load/Stress testler (8 test)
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
