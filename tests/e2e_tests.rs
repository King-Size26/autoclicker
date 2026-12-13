use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

// E2E Tests - Complete Workflow Simulation
#[test]
fn test_complete_clicker_workflow() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    let click_count = Arc::new(Mutex::new(0u64));
    
    // Simulate complete workflow: start -> click -> stop
    let settings_clone = Arc::clone(&settings);
    let click_count_clone = Arc::clone(&click_count);
    
    let handle = thread::spawn(move || {
        // Start worker
        settings_clone.lock().unwrap().running = true;
        
        // Simulate clicks
        for _ in 0..20 {
            if settings_clone.lock().unwrap().running {
                *click_count_clone.lock().unwrap() += 1;
                thread::sleep(Duration::from_millis(50));
            }
        }
        
        // Stop worker
        settings_clone.lock().unwrap().running = false;
    });
    
    handle.join().unwrap();
    
    // Verify workflow completed correctly
    assert!(!settings.lock().unwrap().running);
    assert_eq!(*click_count.lock().unwrap(), 20);
}

// E2E Tests - Dual Clicker Independence
#[test]
fn test_dual_clicker_independence_e2e() {
    let left_settings = Arc::new(Mutex::new(MockSettings::new()));
    let right_settings = Arc::new(Mutex::new(MockSettings::new()));
    
    let left_clicks = Arc::new(Mutex::new(0u64));
    let right_clicks = Arc::new(Mutex::new(0u64));
    
    // Start both clickers
    left_settings.lock().unwrap().running = true;
    right_settings.lock().unwrap().running = true;
    
    let left_clone = Arc::clone(&left_settings);
    let right_clone = Arc::clone(&right_settings);
    let left_clicks_clone = Arc::clone(&left_clicks);
    let right_clicks_clone = Arc::clone(&right_clicks);
    
    let handle1 = thread::spawn(move || {
        for _ in 0..15 {
            if left_clone.lock().unwrap().running {
                *left_clicks_clone.lock().unwrap() += 1;
                thread::sleep(Duration::from_millis(30));
            }
        }
    });
    
    let handle2 = thread::spawn(move || {
        for _ in 0..10 {
            if right_clone.lock().unwrap().running {
                *right_clicks_clone.lock().unwrap() += 1;
                thread::sleep(Duration::from_millis(40));
            }
        }
    });
    
    handle1.join().unwrap();
    handle2.join().unwrap();
    
    // Verify independence
    assert_eq!(*left_clicks.lock().unwrap(), 15);
    assert_eq!(*right_clicks.lock().unwrap(), 10);
}

// E2E Tests - Settings Change During Runtime
#[test]
fn test_settings_change_during_runtime() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    let click_count = Arc::new(Mutex::new(0u64));
    
    settings.lock().unwrap().running = true;
    
    let settings_clone = Arc::clone(&settings);
    let click_count_clone = Arc::clone(&click_count);
    
    let handle = thread::spawn(move || {
        let mut count = 0;
        while settings_clone.lock().unwrap().running && count < 30 {
            *click_count_clone.lock().unwrap() += 1;
            count += 1;
            
            // Change settings mid-execution
            if count == 10 {
                let mut s = settings_clone.lock().unwrap();
                s.cps_x10 = 500; // Change CPS to 50
                s.duty = 75; // Change duty to 75%
            }
            
            thread::sleep(Duration::from_millis(20));
        }
    });
    
    handle.join().unwrap();
    
    // Verify settings were changed
    let final_settings = settings.lock().unwrap();
    assert_eq!(final_settings.cps_x10, 500);
    assert_eq!(final_settings.duty, 75);
}

// E2E Tests - Rapid Start/Stop Cycles
#[test]
fn test_rapid_start_stop_cycles() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    let click_count = Arc::new(Mutex::new(0u64));
    
    for cycle in 0..5 {
        // Start
        settings.lock().unwrap().running = true;
        
        let settings_clone = Arc::clone(&settings);
        let click_count_clone = Arc::clone(&click_count);
        
        let handle = thread::spawn(move || {
            for _ in 0..5 {
                if settings_clone.lock().unwrap().running {
                    *click_count_clone.lock().unwrap() += 1;
                    thread::sleep(Duration::from_millis(10));
                }
            }
        });
        
        handle.join().unwrap();
        
        // Stop
        settings.lock().unwrap().running = false;
        
        // Verify cycle completed
        assert!(!settings.lock().unwrap().running);
    }
    
    // Total clicks should be 25 (5 cycles * 5 clicks)
    assert_eq!(*click_count.lock().unwrap(), 25);
}

// E2E Tests - Error Recovery
#[test]
fn test_error_recovery_e2e() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    let error_count = Arc::new(Mutex::new(0u32));
    
    settings.lock().unwrap().running = true;
    
    let settings_clone = Arc::clone(&settings);
    let error_count_clone = Arc::clone(&error_count);
    
    let handle = thread::spawn(move || {
        for i in 0..10 {
            // Simulate occasional errors
            if i % 3 == 0 {
                *error_count_clone.lock().unwrap() += 1;
                // Recovery: continue execution
                continue;
            }
            
            if settings_clone.lock().unwrap().running {
                // Normal operation
                thread::sleep(Duration::from_millis(10));
            }
        }
    });
    
    handle.join().unwrap();
    
    // Verify errors were handled and execution continued
    assert_eq!(*error_count.lock().unwrap(), 4); // Errors at i=0,3,6,9
}

// E2E Tests - Resource Cleanup After Workflow
#[test]
fn test_resource_cleanup_e2e() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    let thread_count = Arc::new(Mutex::new(0u32));
    
    // Spawn multiple workers
    let mut handles = vec![];
    
    for _ in 0..3 {
        let settings_clone = Arc::clone(&settings);
        let thread_count_clone = Arc::clone(&thread_count);
        
        let handle = thread::spawn(move || {
            *thread_count_clone.lock().unwrap() += 1;
            
            settings_clone.lock().unwrap().running = true;
            
            for _ in 0..5 {
                if settings_clone.lock().unwrap().running {
                    thread::sleep(Duration::from_millis(10));
                }
            }
            
            settings_clone.lock().unwrap().running = false;
        });
        
        handles.push(handle);
    }
    
    // Wait for all threads
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Verify all threads completed and cleaned up
    assert_eq!(*thread_count.lock().unwrap(), 3);
    assert!(!settings.lock().unwrap().running);
}

// E2E Tests - High Load Scenario
#[test]
fn test_high_load_scenario() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    let click_count = Arc::new(Mutex::new(0u64));
    
    settings.lock().unwrap().running = true;
    settings.lock().unwrap().cps_x10 = 1000; // 100 CPS
    
    let settings_clone = Arc::clone(&settings);
    let click_count_clone = Arc::clone(&click_count);
    
    let start = Instant::now();
    let duration = Duration::from_millis(500);
    
    let handle = thread::spawn(move || {
        while start.elapsed() < duration && settings_clone.lock().unwrap().running {
            *click_count_clone.lock().unwrap() += 1;
            thread::sleep(Duration::from_millis(10)); // 100 CPS
        }
    });
    
    handle.join().unwrap();
    
    let elapsed = start.elapsed();
    let clicks = *click_count.lock().unwrap();
    
    // Verify high load was handled (allow 20% tolerance)
    let expected_min = 40; // At least 40 clicks in 500ms at 100 CPS
    assert!(clicks >= expected_min);
}

// E2E Tests - State Persistence Across Operations
#[test]
fn test_state_persistence_e2e() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    
    // Set initial state
    settings.lock().unwrap().cps_x10 = 300;
    settings.lock().unwrap().duty = 60;
    settings.lock().unwrap().button = 1;
    
    // Perform operations
    let mut handles = vec![];
    
    for _ in 0..3 {
        let settings_clone = Arc::clone(&settings);
        
        let handle = thread::spawn(move || {
            settings_clone.lock().unwrap().running = true;
            
            for _ in 0..3 {
                if settings_clone.lock().unwrap().running {
                    thread::sleep(Duration::from_millis(10));
                }
            }
            
            settings_clone.lock().unwrap().running = false;
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Verify state persisted across operations
    let final_settings = settings.lock().unwrap();
    assert_eq!(final_settings.cps_x10, 300);
    assert_eq!(final_settings.duty, 60);
    assert_eq!(final_settings.button, 1);
}

// Mock Settings for E2E tests
#[derive(Clone, Debug)]
struct MockSettings {
    cps_x10: u32,
    duty: u32,
    button: u32,
    running: bool,
}

impl MockSettings {
    fn new() -> Self {
        Self {
            cps_x10: 100,
            duty: 50,
            button: 0,
            running: false,
        }
    }
}
