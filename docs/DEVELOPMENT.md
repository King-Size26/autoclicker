# AutoClicker Development Guide

## Prerequisites

### Required Software
- **Rust Toolchain**: stable-x86_64-pc-windows-gnu
- **MinGW-w64**: GNU toolchain for Windows
- **Git**: For version control

### Installation Steps

1. **Install Rust**
```powershell
# Download and run rustup-init.exe
# Select GNU toolchain when prompted
```

2. **Install MinGW-w64**
```powershell
# Download from winlibs.com
# Extract to C:\Users\alim\AppData\Local\mingw64
```

3. **Configure PATH**
```powershell
$env:PATH = "C:\Users\alim\AppData\Local\mingw64\mingw64\bin;" + $env:PATH
```

## Project Structure

```
autoclicker/
├── src/
│   ├── main.rs           # Main application and UI
│   ├── clicker.rs        # Click worker threads and SendInput
│   └── mouse_hotkey.rs   # Mouse hook and event handling
├── Cargo.toml            # Dependencies and project config
├── README.md             # Project overview
├── CHANGELOG.md          # Version history
├── CONTRIBUTING.md       # Contribution guidelines
└── LICENSE               # MIT License
```

## Building

### Debug Build
```powershell
cargo build
```

### Release Build
```powershell
cargo build --release
```

### Copy Executable
```powershell
Copy-Item "target\release\autoclicker.exe" -Destination "AutoClicker.exe" -Force
```

## Development Workflow

### 1. Make Changes
Edit source files in `src/` directory.

### 2. Test Locally
```powershell
cargo run --release
```

### 3. Commit Changes
```powershell
git add .
git commit -m "Description of changes"
git push origin main
```

## Code Style

### Rust Formatting
```powershell
cargo fmt
```

### Linting
```powershell
cargo clippy
```

## Key Components

### main.rs
- **App struct**: Main application state
- **UI rendering**: egui/eframe interface
- **Event handling**: Mouse button detection

### clicker.rs
- **Settings structs**: Configuration for each worker
- **spawn_worker()**: Thread creation for click generation
- **SendInput integration**: Windows API calls

### mouse_hotkey.rs
- **MouseHotkeyManager**: Hook installation and event handling
- **SetWindowsHookEx**: Low-level mouse hook
- **Message pump**: GetMessageW loop

## Testing

### Manual Testing
1. Run the application
2. Test both left and right click workers
3. Verify mouse button control
4. Check CPS and duty cycle settings

### Automated Testing
Currently no automated tests. Consider adding:
- Unit tests for timing calculations
- Integration tests for SendInput calls
- UI testing with egui test framework

## Debugging

### Common Issues

1. **Hook Installation Fails**
   - Check administrator privileges
   - Verify Windows version compatibility

2. **Timing Issues**
   - Ensure timeBeginPeriod(1) is called
   - Check for system power saving modes

3. **UI Not Responding**
   - Verify message pump is running
   - Check for deadlocks in thread communication

### Debug Tools
- **Windows Event Viewer**: For system-level errors
- **Process Monitor**: For API call tracing
- **Rust Debug Symbols**: Enable with `debug = true` in Cargo.toml

## Performance Optimization

### Timing Accuracy
- Use spin-wait for sub-millisecond precision
- Avoid unnecessary allocations in hot path

### Memory Usage
- Prefer static allocations
- Use atomic operations instead of mutexes where possible

### CPU Usage
- Efficient sleep patterns when idle
- Minimize context switching

## Deployment

### Release Build
```powershell
cargo build --release
# Copy AutoClicker.exe to distribution location
```

### Distribution
- Include README.md and LICENSE
- Provide user guide
- Test on clean Windows installation

## Contributing

1. Fork the repository
2. Create feature branch
3. Make changes
4. Add tests if applicable
5. Submit pull request

See CONTRIBUTING.md for detailed guidelines.
