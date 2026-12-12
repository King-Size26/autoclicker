# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Dual mouse button support (XButton1 = Left Click, XButton2 = Right Click)
- Two independent clicker workers with separate CPS and duty cycle settings
- Low-level mouse hook using Windows API (SetWindowsHookEx)
- Scrollable UI with egui/eframe
- Real-time click counter for each worker

### Changed
- UI redesigned for dual clicker control
- Removed keyboard hotkey customization (not needed)
- Simplified interface with two main sections

### Fixed
- Mouse button detection using Windows API hook
- Message pump implementation for hook event processing

## [1.0.0] - 2026-12-12

### Added
- Initial release with basic autoclicker functionality
- CPS adjustment (1-100 clicks per second)
- Duty cycle percentage control
- Mouse button selection (left, right, middle)
- Global hotkey support (F6 default)
- Click counter

### Features
- Windows API integration for mouse clicks (SendInput)
- High-resolution timing with timeBeginPeriod(1)
- Modern dark theme UI
