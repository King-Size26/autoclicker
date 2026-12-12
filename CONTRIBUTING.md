# Contributing to AutoClicker

Thank you for your interest in contributing to AutoClicker!

## How to Contribute

### Reporting Bugs
- Use the GitHub issue tracker
- Describe the bug clearly
- Include steps to reproduce
- Mention your Windows version and Rust toolchain

### Suggesting Enhancements
- Open an issue with the "enhancement" label
- Explain why this feature would be useful
- Provide examples of how it would work

### Pull Requests
1. Fork the repository
2. Create a new branch from `main`
3. Make your changes
4. Add tests if applicable
5. Update documentation
6. Submit a pull request

## Development Setup

### Prerequisites
- Rust toolchain (stable-x86_64-pc-windows-gnu)
- MinGW-w64 for GNU toolchain

### Building
```powershell
# Add MinGW to PATH
$env:PATH = "C:\Users\alim\AppData\Local\mingw64\mingw64\bin;" + $env:PATH

# Build release
cargo build --release

# Copy executable
Copy-Item "target\release\autoclicker.exe" -Destination "AutoClicker.exe" -Force
```

## Code Style
- Follow Rust standard formatting (`cargo fmt`)
- Write descriptive commit messages
- Add comments for complex logic

## License
By contributing, you agree that your contributions will be licensed under the MIT License.
