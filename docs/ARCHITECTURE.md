# AutoClicker Architecture

## Overview

AutoClicker is a dual-button autoclicker application built in Rust with Windows API integration. It features two independent clicker workers controlled by mouse side buttons (XButton1 and XButton2).

## System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        AutoClicker                          │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                    main.rs (UI)                      │  │
│  │  - egui/eframe interface                             │  │
│  │  - Mouse hotkey event listening                      │  │
│  │  - CPS/Duty cycle controls                           │  │
│  └────────────────────┬─────────────────────────────────┘  │
│                       │                                     │
│         ┌─────────────┴─────────────┐                      │
│         │                           │                      │
│  ┌──────▼────────┐        ┌────────▼────────┐             │
│  │  Settings     │        │  Settings2      │             │
│  │  (Left Click) │        │  (Right Click)  │             │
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
│  │  - WM_XBUTTONDOWN detection                         │  │
│  │  - XBUTTON1/XBUTTON2 handling                       │  │
│  │  - Message pump (GetMessageW)                       │  │
│  └──────────────────────────────────────────────────────┘  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## Components

### 1. UI Layer (main.rs)
- **Framework**: egui/eframe for cross-platform GUI
- **Features**: 
  - Scrollable interface
  - Two independent control sections
  - Real-time click counters
  - Start/Stop buttons for each worker

### 2. Settings Management
- **Settings struct**: Left click configuration
- **Settings2 struct**: Right click configuration
- **Atomic operations**: Thread-safe updates via AtomicU32, AtomicBool

### 3. Clicker Workers (clicker.rs)
- **spawn_worker()**: Left click worker thread
- **spawn_worker2()**: Right click worker thread
- **Timing**: High-resolution timing with timeBeginPeriod(1)
- **SendInput**: Windows API for mouse click simulation

### 4. Mouse Hook System (mouse_hotkey.rs)
- **SetWindowsHookEx**: Low-level mouse hook installation
- **WH_MOUSE_LL**: Mouse event interception
- **Message Pump**: GetMessageW loop for hook processing
- **XButton Detection**: WM_XBUTTONDOWN handling

## Data Flow

```
User Input (Mouse Button)
           ↓
    Windows Hook System
           ↓
    mouse_hotkey.rs (Event Detection)
           ↓
    main.rs (Toggle Logic)
           ↓
    Settings Update (Atomic)
           ↓
    Clicker Worker Thread
           ↓
    SendInput API Call
           ↓
    Mouse Event Generated
```

## Threading Model

- **Main Thread**: UI rendering and event processing
- **Worker Thread 1**: Left click generation
- **Worker Thread 2**: Right click generation
- **Hook Thread**: Mouse event interception and message pumping

## Windows API Integration

### SendInput
- Simulates mouse button press/release
- Flags: MOUSEEVENTF_LEFTDOWN/UP, RIGHTDOWN/UP

### SetWindowsHookEx
- Installs low-level mouse hook (WH_MOUSE_LL)
- Intercepts WM_XBUTTONDOWN messages

### timeBeginPeriod
- Sets system timer resolution to 1ms
- Improves timing accuracy for click intervals

## Performance Considerations

- **Timing Accuracy**: timeBeginPeriod(1) ensures 1ms resolution
- **Thread Safety**: Atomic operations prevent race conditions
- **Memory Usage**: Minimal footprint with static allocations
- **CPU Usage**: Efficient spin-wait for precise timing

## Security Notes

- No network communication
- Local-only operation
- Requires admin privileges for hook installation
- No persistent data storage
