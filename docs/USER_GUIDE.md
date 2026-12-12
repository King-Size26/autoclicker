# AutoClicker User Guide

## Getting Started

### Installation
1. Download `AutoClicker.exe` from the releases page
2. Run the executable (no installation required)
3. Grant administrator privileges if prompted

### First Launch
When you first launch AutoClicker, you'll see two main sections:
- **SOL TIK** (Left Click) - Controlled by XButton1
- **SAĞ TIK** (Right Click) - Controlled by XButton2

## Interface Overview

### Left Click Section
- **CPS Slider**: Adjust clicks per second (1-100)
- **Basma Slider**: Adjust duty cycle percentage (1-100%)
- **Toplam tık**: Total click counter
- **BAŞLAT/DURDUR Button**: Start/stop left click worker

### Right Click Section
- **CPS Slider**: Adjust clicks per second (1-100)
- **Basma Slider**: Adjust duty cycle percentage (1-100%)
- **Toplam tık**: Total click counter
- **BAŞLAT/DURDUR Button**: Start/stop right click worker

## Mouse Button Control

### XButton1 (Left Side Button)
- Toggles left click worker on/off
- Typically the "Back" button on your mouse

### XButton2 (Right Side Button)
- Toggles right click worker on/off
- Typically the "Forward" button on your mouse

## Configuration Tips

### CPS Settings
- **Low CPS (1-10)**: Gentle clicking, good for most applications
- **Medium CPS (11-30)**: Moderate speed, suitable for games
- **High CPS (31-100)**: Fast clicking, use with caution

### Duty Cycle Settings
- **Low Duty (1-30%)**: Short press, long release
- **Medium Duty (31-70%)**: Balanced press/release
- **High Duty (71-100%)**: Long press, short release

### Recommended Settings
- **General Use**: CPS 10, Duty 50%
- **Gaming**: CPS 20, Duty 30%
- **Rapid Fire**: CPS 50, Duty 20%

## Troubleshooting

### Mouse Buttons Not Working
1. Check if your mouse has side buttons (XButton1/XButton2)
2. Try clicking the BAŞLAT/DURDUR buttons instead
3. Restart the application

### Clicks Not Registering
1. Check if the target application accepts simulated clicks
2. Try different CPS and duty cycle settings
3. Ensure no other autoclicker is running

### Application Crashes
1. Run as administrator
2. Check Windows Event Viewer for errors
3. Reinstall the application

## Advanced Usage

### Multiple Applications
You can run AutoClicker alongside other applications, but be careful:
- Some games may detect autoclickers
- Use moderate CPS to avoid detection
- Test in safe environments first

### Timing Precision
AutoClicker uses high-resolution timing:
- timeBeginPeriod(1) for 1ms accuracy
- Spin-wait for sub-millisecond precision
- Consistent click intervals

## Keyboard Shortcuts
Currently, AutoClicker doesn't support keyboard shortcuts. All control is via mouse buttons or UI buttons.

## Safety Warnings
- Use at your own risk
- Some applications may ban accounts for autoclicking
- Test in controlled environments first
- Don't use in competitive online games

## Support
For issues and feature requests, please open an issue on GitHub:
https://github.com/King-Size26/autoclicker/issues
