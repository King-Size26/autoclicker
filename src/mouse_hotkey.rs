use windows_sys::Win32::UI::WindowsAndMessaging::{
    SetWindowsHookExW, CallNextHookEx, MSLLHOOKSTRUCT,
    WM_XBUTTONDOWN, XBUTTON1, XBUTTON2,
    GetMessageW, TranslateMessage, DispatchMessageW, MSG,
};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM, HINSTANCE, POINT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use std::sync::mpsc::{self, Sender};
use std::thread;

#[derive(Clone, Copy, Debug)]
pub enum MouseButton {
    Back,
    Forward,
}

impl std::fmt::Display for MouseButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MouseButton::Back => write!(f, "Mouse Geri"),
            MouseButton::Forward => write!(f, "Mouse İleri"),
        }
    }
}

// Global sender - hook'tan erişebilmek için
static mut TX_SENDER: Option<Sender<MouseButton>> = None;

pub struct MouseHotkeyManager {
    rx: std::sync::mpsc::Receiver<MouseButton>,
    _handle: Option<thread::JoinHandle<()>>,
}

impl MouseHotkeyManager {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        
        // Global sender'ı ayarla
        unsafe {
            TX_SENDER = Some(tx);
        }
        
        let handle = thread::spawn(move || {
            unsafe {
                let h_module: HINSTANCE = GetModuleHandleW(std::ptr::null());
                
                let hook_result = SetWindowsHookExW(
                    14, // WH_MOUSE_LL
                    Some(hook_proc),
                    h_module,
                    0, // Global hook
                );

                if hook_result == 0 {
                    eprintln!("Mouse hook kurulamadı!");
                    return;
                }

                // Mesaj döngüsü - hook'un çalışması için gerekli
                let mut msg = MSG {
                    hwnd: 0, // NULL HWND
                    message: 0,
                    wParam: 0,
                    lParam: 0,
                    time: 0,
                    pt: POINT { x: 0, y: 0 },
                };

                loop {
                    let ret = GetMessageW(&mut msg, 0, 0, 0); // NULL HWND
                    if ret <= 0 {
                        break; // WM_QUIT veya hata
                    }
                    
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        });

        Self {
            rx,
            _handle: Some(handle),
        }
    }

    pub fn try_recv(&self) -> Option<MouseButton> {
        self.rx.try_recv().ok()
    }

    pub fn is_registered(&self) -> bool {
        true // Hook her zaman aktif
    }

    pub fn get_hotkey(&self) -> Option<MouseButton> {
        None // Şimdilik basit tut
    }
}

// Hook procedure - global sender'ı kullanır
unsafe extern "system" fn hook_proc(nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    if nCode >= 0 {
        let ms = &*(lParam as *const MSLLHOOKSTRUCT);
        
        match wParam as u32 {
            WM_XBUTTONDOWN => {
                // mouseData içinde XButton bilgisi var (üst 16 bit)
                let button = ((ms.mouseData as u32) >> 16) & 0xFFFF;
                
                match button as u16 {
                    XBUTTON1 => {
                        if let Some(ref tx) = TX_SENDER {
                            let _ = tx.send(MouseButton::Back);
                        }
                    }
                    XBUTTON2 => {
                        if let Some(ref tx) = TX_SENDER {
                            let _ = tx.send(MouseButton::Forward);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    
    CallNextHookEx(0, nCode, wParam, lParam)
}