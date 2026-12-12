# AutoClicker API Documentation

## Core Modules

### clicker.rs

#### Settings Struct
```rust
pub struct Settings {
    pub cps_x10: AtomicU32,    // CPS × 10 (for 0.1 precision)
    pub duty: AtomicU32,       // Duty cycle percentage (1-100)
    pub button: AtomicU32,     // 0=left, 1=right, 2=middle
    pub running: AtomicBool,   // Worker active state
    pub clicks: AtomicU64,     // Total click counter
}
```

#### spawn_worker()
```rust
pub fn spawn_worker(settings: Arc<Settings>)
```
Spawns a new thread for left click generation.

**Parameters:**
- `settings`: Shared settings configuration

**Behavior:**
- Runs in separate thread
- Uses timeBeginPeriod(1) for high-resolution timing
- Calculates interval based on CPS and duty cycle
- Sends mouse events via SendInput API

#### spawn_worker2()
```rust
pub fn spawn_worker2(settings: Arc<Settings2>)
```
Spawns a new thread for right click generation.

**Parameters:**
- `settings`: Shared settings configuration (button always = 1)

### mouse_hotkey.rs

#### MouseHotkeyManager
```rust
pub struct MouseHotkeyManager {
    rx: std::sync::mpsc::Receiver<MouseButton>,
    _handle: Option<thread::JoinHandle<()>>,
}
```

**Methods:**
- `new()`: Creates new manager and installs hook
- `try_recv()`: Non-blocking check for mouse events
- `is_registered()`: Returns true (hook always active)

#### MouseButton Enum
```rust
pub enum MouseButton {
    Back,     // XButton1 (left side button)
    Forward,  // XButton2 (right side button)
}
```

### main.rs

#### App Struct
```rust
struct App {
    settings: Arc<Settings>,      // Left click configuration
    settings2: Arc<Settings2>,    // Right click configuration
    cps: u32,                     // Left click CPS (1-100)
    duty: u32,                    // Left click duty cycle (1-100)
    button: u32,                  // Left click button type
    cps2: u32,                    // Right click CPS (1-100)
    duty2: u32,                   // Right click duty cycle (1-100)
    mouse_hotkey_manager: MouseHotkeyManager,
}
```

#### Methods
- `new()`: Initializes app with default settings
- `toggle1()`: Toggles left click worker
- `toggle2()`: Toggles right click worker
- `push_settings()`: Updates settings from UI values

## Windows API Functions

### SendInput
```rust
#[link(name = "user32")]
extern "system" {
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
}
```

**Usage:** Simulates mouse button press/release events.

### SetWindowsHookEx
```rust
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SetWindowsHookExW, WH_MOUSE_LL, MSLLHOOKSTRUCT
};
```

**Usage:** Installs low-level mouse hook for XButton detection.

### timeBeginPeriod
```rust
#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
}
```

**Usage:** Sets system timer resolution to 1ms for accurate timing.

## Event Flow

### Mouse Button Press
1. Windows generates WM_XBUTTONDOWN message
2. Hook procedure in mouse_hotkey.rs intercepts event
3. Event sent through channel to main thread
4. App struct processes event and toggles appropriate worker
5. Worker thread generates mouse clicks via SendInput

### Click Generation
1. Worker thread calculates timing based on CPS and duty cycle
2. SendInput called with appropriate flags (LEFTDOWN/UP, RIGHTDOWN/UP)
3. Click counter incremented atomically
4. Loop continues until running flag is false

## Configuration

### CPS (Clicks Per Second)
- Range: 1-100
- Precision: 0.1 (stored as ×10)
- Formula: `interval_ms = 1000.0 / cps`

### Duty Cycle
- Range: 1-100%
- Controls hold duration vs rest duration
- Formula: `hold_ms = interval_ms * (duty / 100.0)`

### Button Types
- 0: Left click (MOUSEEVENTF_LEFTDOWN/UP)
- 1: Right click (MOUSEEVENTF_RIGHTDOWN/UP)
- 2: Middle click (MOUSEEVENTF_MIDDLEDOWN/UP)

## Error Handling

### Hook Installation Failure
- Returns error message to console
- Application continues without mouse button support
- UI buttons still functional

### Invalid Settings
- CPS clamped to minimum 5 (0.5 CPS)
- Duty cycle clamped to 1-100 range
- Button type limited to 0-2

## Performance Metrics

### Timing Accuracy
- Target: ±1ms precision
- Achieved via timeBeginPeriod(1)
- Spin-wait for sub-millisecond accuracy

### Memory Usage
- Static allocations only
- No dynamic heap allocation in hot path
- Atomic operations for thread safety

### CPU Usage
- Efficient spin-wait during hold periods
- Sleep(5ms) when idle
- Minimal overhead in click generation loop
