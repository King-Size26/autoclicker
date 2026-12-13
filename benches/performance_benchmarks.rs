use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::time::{Duration, Instant};

// Benchmark - CPS Calculation Performance
fn bench_cps_calculation(c: &mut Criterion) {
    c.bench_function("cps_calculation", |b| {
        b.iter(|| {
            let cps_x10 = black_box(500u32);
            let cps = black_box(cps_x10 as f64 / 10.0);
            let interval_ms = black_box(1000.0 / cps);
            interval_ms
        })
    });
}

// Benchmark - Duty Cycle Calculation Performance
fn bench_duty_cycle_calculation(c: &mut Criterion) {
    c.bench_function("duty_cycle_calculation", |b| {
        b.iter(|| {
            let interval_ms = black_box(100.0);
            let duty = black_box(50u32 as f64 / 100.0);
            let hold_ms = black_box(interval_ms * duty);
            let rest_ms = black_box(interval_ms - hold_ms);
            (hold_ms, rest_ms)
        })
    });
}

// Benchmark - Timing Loop Performance
fn bench_timing_loop(c: &mut Criterion) {
    c.bench_function("timing_loop", |b| {
        b.iter(|| {
            let start = Instant::now();
            let target = Duration::from_millis(10);
            
            while start.elapsed() < target {
                black_box(std::hint::spin_loop());
            }
        })
    });
}

// Benchmark - Atomic Operations Performance
fn bench_atomic_operations(c: &mut Criterion) {
    use std::sync::atomic::{AtomicU64, Ordering};
    
    c.bench_function("atomic_operations", |b| {
        let counter = AtomicU64::new(0);
        
        b.iter(|| {
            for _ in 0..1000 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        })
    });
}

// Benchmark - Mutex Operations Performance
fn bench_mutex_operations(c: &mut Criterion) {
    use std::sync::{Arc, Mutex};
    
    c.bench_function("mutex_operations", |b| {
        let counter = Arc::new(Mutex::new(0u64));
        
        b.iter(|| {
            for _ in 0..100 {
                let mut counter = counter.lock().unwrap();
                *counter += 1;
            }
        })
    });
}

// Benchmark - Thread Spawn Performance
fn bench_thread_spawn(c: &mut Criterion) {
    c.bench_function("thread_spawn", |b| {
        b.iter(|| {
            let handle = std::thread::spawn(|| {
                black_box(42);
            });
            handle.join().unwrap();
        })
    });
}

// Benchmark - Settings Clone Performance
fn bench_settings_clone(c: &mut Criterion) {
    #[derive(Clone)]
    struct Settings {
        cps_x10: u32,
        duty: u32,
        button: u32,
    }
    
    c.bench_function("settings_clone", |b| {
        let settings = Settings {
            cps_x10: 500,
            duty: 50,
            button: 0,
        };
        
        b.iter(|| {
            let cloned = black_box(&settings).clone();
            (cloned.cps_x10, cloned.duty, cloned.button)
        })
    });
}

// Benchmark - Click Counter Increment Performance
fn bench_click_counter(c: &mut Criterion) {
    use std::sync::atomic::{AtomicU64, Ordering};
    
    c.bench_function("click_counter_increment", |b| {
        let counter = AtomicU64::new(0);
        
        b.iter(|| {
            counter.fetch_add(1, Ordering::SeqCst);
        })
    });
}

// Benchmark - State Check Performance
fn bench_state_check(c: &mut Criterion) {
    use std::sync::atomic::{AtomicBool, Ordering};
    
    c.bench_function("state_check", |b| {
        let running = AtomicBool::new(true);
        
        b.iter(|| {
            black_box(running.load(Ordering::Relaxed))
        })
    });
}

// Benchmark - Combined Operations Performance
fn bench_combined_operations(c: &mut Criterion) {
    use std::sync::atomic::{AtomicU64, AtomicBool, Ordering};
    
    c.bench_function("combined_operations", |b| {
        let counter = AtomicU64::new(0);
        let running = AtomicBool::new(true);
        
        b.iter(|| {
            if black_box(running.load(Ordering::Relaxed)) {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        })
    });
}

criterion_group!(
    benches,
    bench_cps_calculation,
    bench_duty_cycle_calculation,
    bench_timing_loop,
    bench_atomic_operations,
    bench_mutex_operations,
    bench_thread_spawn,
    bench_settings_clone,
    bench_click_counter,
    bench_state_check,
    bench_combined_operations
);

criterion_main!(benches);
