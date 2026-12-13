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

```mermaid
graph TB
    subgraph Root[Proje Kök Dizini]
        CargoToml[Cargo.toml<br/>Bağımlılıklar ve konfigürasyon]
        Readme[README.md<br/>Proje dokümantasyonu]
        RunTests[run_tests.ps1<br/>Test script'i]
        
        subgraph Src[src/ - Kaynak Kodlar]
            Main[main.rs<br/>Ana uygulama ve UI<br/>10.8 KB]
            Clicker[clicker.rs<br/>Clicker worker'ları ve SendInput<br/>6.5 KB]
            MouseHotkey[mouse_hotkey.rs<br/>Mouse hook ve event dinleme<br/>3.8 KB]
            Hotkey[hotkey.rs<br/>Eski hotkey modülü<br/>4.6 KB - kullanılmıyor]
        end
        
        subgraph Tests[tests/ - Test Suite 54 Test]
            UnitTests[unit_tests.rs<br/>13 test - CPS, Duty, Timing]
            IntegrationTests[integration_tests.rs<br/>10 test - Worker lifecycle]
            E2ETests[e2e_tests.rs<br/>8 test - Complete workflows]
            SecurityTests[security_tests.rs<br/>11 test - Validation, Race conditions]
            LoadStressTests[load_stress_tests.rs<br/>8 test - High CPS, Multiple workers]
        end
        
        subgraph Benches[benches/ - Benchmark'lar 10]
            PerfBenchmarks[performance_benchmarks.rs<br/>CPS calculation, Atomic operations]
        end
        
        subgraph Docs[docs/ - Dokümantasyon]
            Architecture[ARCHITECTURE.md<br/>Mimari dokümantasyon]
            API[API.md<br/>API referansı]
            UserGuide[USER_GUIDE.md<br/>Kullanım kılavuzu]
            Development[DEVELOPMENT.md<br/>Geliştirme rehberi]
            Testing[TESTING.md<br/>Test kılavuzu]
        end
        
        subgraph Other[Diğer Dosyalar]
            Gitignore[.gitignore]
            License[LICENSE<br/>MIT License]
            Changelog[CHANGELOG.md]
            Contributing[CONTRIBUTING.md]
            Exe[AutoClicker.exe<br/>Compiled binary]
            CalistirCmd[Calistir.cmd<br/>Hızlı çalıştırma script'i]
        end
    end
    
    style Src fill:#e1f5ff
    style Tests fill:#fff4e1
    style Benches fill:#e8f5e9
    style Docs fill:#fce4ec
    style Other fill:#f3e5f5
```

## Testler

Proje kapsamlı bir test suite içerir:

### Test Özeti

| Kategori | Dosya | Test Sayısı | Kapsam |
|----------|-------|-------------|--------|
| **Unit Tests** | `unit_tests.rs` | 13 | CPS, Duty cycle, Timing, Boundary values |
| **Integration Tests** | `integration_tests.rs` | 10 | Worker lifecycle, Concurrency, State transitions |
| **E2E Tests** | `e2e_tests.rs` | 8 | Complete workflows, Dual clicker, Error recovery |
| **Security Tests** | `security_tests.rs` | 11 | Input validation, Race conditions, Memory safety |
| **Load/Stress Tests** | `load_stress_tests.rs` | 8 | High CPS, Multiple workers, Soak testing |
| **Property-Based Tests** | (unit_tests.rs içinde) | 4 | Range validation, Timing consistency |
| **Performance Benchmarks** | `performance_benchmarks.rs` | 10 | CPS calculation, Atomic operations, Thread spawn |

**Toplam: 54 test + 10 benchmark**

### Test Çalıştırma

```powershell
# Tüm testleri çalıştır (54 test)
.\run_tests.ps1

# Belirli test kategorilerini çalıştır
cargo test --test unit_tests        # 13 test
cargo test --test integration_tests # 10 test
cargo test --test e2e_tests         # 8 test
cargo test --test security_tests    # 11 test
cargo test --test load_stress_tests # 8 test

# Benchmark'ları çalıştır (10 benchmark)
cargo bench
```

### Test Kapsamı

#### ✅ Unit Tests (13 test)
- CPS hesaplama mantığı
- Duty cycle hesaplamaları
- Button type validation
- Running state management
- Click counter operations
- Timing calculations
- Hold/Rest time calculations
- Boundary value testing

#### ✅ Integration Tests (10 test)
- Worker thread lifecycle management
- Multiple workers independence
- Settings update propagation
- Concurrent settings access
- Timing accuracy verification
- State transitions
- Error handling
- Resource cleanup
- Timeout handling
- Circuit breaker pattern

#### ✅ E2E Tests (8 test)
- Complete clicker workflow simulation
- Dual clicker independence
- Settings changes during runtime
- Rapid start/stop cycles
- Error recovery
- Resource cleanup after workflow
- High load scenarios
- State persistence across operations

#### ✅ Security Tests (11 test)
- Input validation (CPS, duty cycle, button type)
- Race condition prevention
- Deadlock prevention
- Resource exhaustion prevention
- State corruption prevention
- Memory safety
- Injection prevention
- Privilege escalation prevention
- Audit logging

#### ✅ Load/Stress Tests (8 test)
- High CPS stress test (100 CPS sustained)
- Multiple workers stress test (10 concurrent workers)
- Rapid settings changes stress test
- Memory pressure test (1000 instances)
- Thread exhaustion test (50 threads)
- Sustained load/soak test (5 seconds)
- Recovery after stress
- Concurrent access under load

#### ✅ Property-Based Tests (4 test)
- CPS range validation (1-100)
- Duty cycle range validation (1-100%)
- Button type validation (0-2)
- Timing consistency

#### ✅ Performance Benchmarks (10 benchmark)
- CPS calculation performance
- Duty cycle calculation performance
- Timing loop performance
- Atomic operations performance
- Mutex operations performance
- Thread spawn performance
- Settings clone performance
- Click counter increment performance
- State check performance
- Combined operations performance

Detaylı bilgi için [Test Kılavuzu](docs/TESTING.md) sayfasına bakın.

## Bilinen Sorunlar

- Bazı mouse'larda XButton event'leri gönderilmeyebilir
- High DPI ekranlarda UI ölçeklenebilirliği sınırlı

## Lisans

MIT License

## Katkıda Bulunma

Pull request'ler memnuniyetle karşılanır. Büyük değişiklikler için lütfen önce bir issue açın.
