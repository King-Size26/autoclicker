use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Settings {
    /// Saniyedeki tık sayısı × 10 (0,1 hassasiyet için).
    pub cps_x10: AtomicU32,
    /// Tıklama aralığının yüzde kaçında tuşun basılı kalacağı (1..=100).
    pub duty: AtomicU32,
    /// 0 = sol, 1 = sağ, 2 = orta.
    pub button: AtomicU32,
    pub running: AtomicBool,
    pub clicks: AtomicU64,
}

impl Settings {
    pub fn new() -> Self {
        Self {
            cps_x10: AtomicU32::new(100),
            duty: AtomicU32::new(50),
            button: AtomicU32::new(0),
            running: AtomicBool::new(false),
            clicks: AtomicU64::new(0),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

/// İkinci clicker için ayrı settings (sağ tık için)
pub struct Settings2 {
    pub cps_x10: AtomicU32,
    pub duty: AtomicU32,
    pub button: AtomicU32, // Her zaman 1 (sağ tık)
    pub running: AtomicBool,
    pub clicks: AtomicU64,
}

impl Settings2 {
    pub fn new() -> Self {
        Self {
            cps_x10: AtomicU32::new(100),
            duty: AtomicU32::new(50),
            button: AtomicU32::new(1), // Sağ tık
            running: AtomicBool::new(false),
            clicks: AtomicU64::new(0),
        }
    }
}

impl Default for Settings2 {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
struct MouseInput {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    flags: u32,
    time: u32,
    extra_info: usize,
}

#[repr(C)]
struct Input {
    kind: u32,
    mi: MouseInput,
}

#[link(name = "user32")]
extern "system" {
    fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
}

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
}

const MOUSEINPUT_KIND: u32 = 0;

fn send(button: u32, down: bool) {
    let flags = match (button, down) {
        (0, true) => 0x0002,  // LEFTDOWN
        (0, false) => 0x0004, // LEFTUP
        (1, true) => 0x0008,  // RIGHTDOWN
        (1, false) => 0x0010, // RIGHTUP
        (_, true) => 0x0020,  // MIDDLEDOWN
        (_, false) => 0x0040, // MIDDLEUP
    };

    let input = Input {
        kind: MOUSEINPUT_KIND,
        mi: MouseInput {
            dx: 0,
            dy: 0,
            mouse_data: 0,
            flags,
            time: 0,
            extra_info: 0,
        },
    };

    unsafe {
        SendInput(1, &input, std::mem::size_of::<Input>() as i32);
    }
}

pub fn spawn_worker(settings: Arc<Settings>) {
    std::thread::spawn(move || {
        unsafe {
            timeBeginPeriod(1);
        }

        loop {
            if !settings.running.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }

            let cps = (settings.cps_x10.load(Ordering::Relaxed).max(5)) as f64 / 10.0;
            let interval_ms = 1000.0 / cps;
            let duty = settings.duty.load(Ordering::Relaxed).clamp(1, 100) as f64 / 100.0;
            let hold_ms = (interval_ms * duty).max(1.0);
            let rest_ms = (interval_ms - hold_ms).max(0.5);
            let button = settings.button.load(Ordering::Relaxed).min(2);

            let mut deadline = Instant::now();

            // Çift tıklama - CPS sınırını aşmak için
            send(button, true);
            settings.clicks.fetch_add(1, Ordering::Relaxed);
            
            // İkinci tıklama (hile)
            send(button, true);
            settings.clicks.fetch_add(1, Ordering::Relaxed);

            deadline += Duration::from_secs_f64(hold_ms / 1000.0);
            wait_until(deadline, &settings);

            if !settings.running.load(Ordering::Relaxed) {
                send(button, false);
                continue;
            }
            send(button, false);

            deadline += Duration::from_secs_f64(rest_ms / 1000.0);
            wait_until(deadline, &settings);
        }
    });
}

/// İkinci clicker worker (sağ tık için)
pub fn spawn_worker2(settings: Arc<Settings2>) {
    std::thread::spawn(move || {
        unsafe {
            timeBeginPeriod(1);
        }

        loop {
            if !settings.running.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }

            let cps = (settings.cps_x10.load(Ordering::Relaxed).max(5)) as f64 / 10.0;
            let interval_ms = 1000.0 / cps;
            let duty = settings.duty.load(Ordering::Relaxed).clamp(1, 100) as f64 / 100.0;
            let hold_ms = (interval_ms * duty).max(1.0);
            let rest_ms = (interval_ms - hold_ms).max(0.5);
            let button = settings.button.load(Ordering::Relaxed).min(2);

            let mut deadline = Instant::now();

            // Çift tıklama - CPS sınırını aşmak için
            send(button, true);
            settings.clicks.fetch_add(1, Ordering::Relaxed);
            
            // İkinci tıklama (hile)
            send(button, true);
            settings.clicks.fetch_add(1, Ordering::Relaxed);

            deadline += Duration::from_secs_f64(hold_ms / 1000.0);
            wait_until2(deadline, &settings);

            if !settings.running.load(Ordering::Relaxed) {
                send(button, false);
                continue;
            }
            send(button, false);

            deadline += Duration::from_secs_f64(rest_ms / 1000.0);
            wait_until2(deadline, &settings);
        }
    });
}

fn wait_until(deadline: Instant, settings: &Settings) {
    loop {
        if !settings.running.load(Ordering::Relaxed) {
            return;
        }
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        let remaining = deadline - now;
        if remaining > Duration::from_millis(2) {
            std::thread::sleep(Duration::from_millis(1));
        } else {
            std::hint::spin_loop();
        }
    }
}

fn wait_until2(deadline: Instant, settings: &Settings2) {
    loop {
        if !settings.running.load(Ordering::Relaxed) {
            return;
        }
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        let remaining = deadline - now;
        if remaining > Duration::from_millis(2) {
            std::thread::sleep(Duration::from_millis(1));
        } else {
            std::hint::spin_loop();
        }
    }
}
