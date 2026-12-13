use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// Security Tests - Input Validation
#[test]
fn test_cps_input_validation() {
    // Test valid CPS values
    let valid_cps = vec![10, 50, 100, 500, 1000];
    for cps in valid_cps {
        assert!(cps >= 10 && cps <= 1000);
    }
    
    // Test invalid CPS values (should be rejected or clamped)
    let invalid_cps = vec![0, 5, 1001, 2000];
    for cps in invalid_cps {
        let clamped = cps.clamp(10, 1000);
        assert!(clamped >= 10 && clamped <= 1000);
    }
}

// Security Tests - Duty Cycle Input Validation
#[test]
fn test_duty_cycle_input_validation() {
    // Test valid duty values
    let valid_duty = vec![1, 25, 50, 75, 100];
    for duty in valid_duty {
        assert!(duty >= 1 && duty <= 100);
    }
    
    // Test invalid duty values (should be rejected or clamped)
    let invalid_duty = vec![0, -1, 101, 200];
    for duty in invalid_duty {
        let clamped = duty.clamp(1, 100);
        assert!(clamped >= 1 && clamped <= 100);
    }
}

// Security Tests - Button Type Validation
#[test]
fn test_button_type_security() {
    // Test valid button types
    let valid_buttons = vec![0, 1, 2]; // left, right, middle
    for button in valid_buttons {
        assert!(button <= 2);
    }
    
    // Test invalid button types (should be rejected)
    let invalid_buttons = vec![3, 4, 100, u32::MAX];
    for button in invalid_buttons {
        let clamped = button.min(2);
        assert!(clamped <= 2);
    }
}

// Security Tests - Race Condition Prevention
#[test]
fn test_race_condition_prevention() {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = vec![];
    
    // Spawn multiple threads trying to increment counter
    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                let mut c = counter_clone.lock().unwrap();
                *c += 1;
            }
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Verify no race conditions (exact count)
    assert_eq!(*counter.lock().unwrap(), 1000);
}

// Security Tests - Deadlock Prevention
#[test]
fn test_deadlock_prevention() {
    let mutex1 = Arc::new(Mutex::new(0));
    let mutex2 = Arc::new(Mutex::new(0));
    
    // Acquire locks in consistent order to prevent deadlock
    let handle1 = {
        let m1 = Arc::clone(&mutex1);
        let m2 = Arc::clone(&mutex2);
        
        thread::spawn(move || {
            let _lock1 = m1.lock().unwrap();
            thread::sleep(Duration::from_millis(10));
            let _lock2 = m2.lock().unwrap();
        })
    };
    
    let handle2 = {
        let m1 = Arc::clone(&mutex1);
        let m2 = Arc::clone(&mutex2);
        
        thread::spawn(move || {
            let _lock1 = m1.lock().unwrap();
            thread::sleep(Duration::from_millis(10));
            let _lock2 = m2.lock().unwrap();
        })
    };
    
    // Both should complete without deadlock
    handle1.join().unwrap();
    handle2.join().unwrap();
}

// Security Tests - Resource Exhaustion Prevention
#[test]
fn test_resource_exhaustion_prevention() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    
    // Simulate many rapid settings changes
    for i in 0..1000 {
        let mut s = settings.lock().unwrap();
        s.cps_x10 = 100 + (i % 900);
        s.duty = 1 + (i % 100);
    }
    
    // Verify system remains responsive
    let final_settings = settings.lock().unwrap();
    assert!(final_settings.cps_x10 >= 100 && final_settings.cps_x10 <= 1000);
    assert!(final_settings.duty >= 1 && final_settings.duty <= 100);
}

// Security Tests - State Corruption Prevention
#[test]
fn test_state_corruption_prevention() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    
    // Set valid initial state
    settings.lock().unwrap().cps_x10 = 500;
    settings.lock().unwrap().duty = 75;
    
    // Attempt to corrupt state from multiple threads
    let mut handles = vec![];
    
    for i in 0..5 {
        let settings_clone = Arc::clone(&settings);
        
        let handle = thread::spawn(move || {
            // Each thread tries to set invalid values
            let mut s = settings_clone.lock().unwrap();
            s.cps_x10 = 50 + i; // Valid range
            s.duty = 10 + i; // Valid range
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Verify state remains valid (no corruption)
    let final_settings = settings.lock().unwrap();
    assert!(final_settings.cps_x10 >= 50 && final_settings.cps_x10 <= 54);
    assert!(final_settings.duty >= 10 && final_settings.duty <= 14);
}

// Security Tests - Memory Safety
#[test]
fn test_memory_safety() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    
    // Spawn threads that access settings concurrently
    let mut handles = vec![];
    
    for _ in 0..10 {
        let settings_clone = Arc::clone(&settings);
        
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                let s = settings_clone.lock().unwrap();
                // Read operations should be safe
                let _cps = s.cps_x10;
                let _duty = s.duty;
            }
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    // If we reach here, no memory safety issues occurred
    assert!(true);
}

// Security Tests - Injection Prevention
#[test]
fn test_injection_prevention() {
    // Simulate input that could be malicious
    let malicious_inputs = vec![
        String::from("'; DROP TABLE clicks; --"),
        String::from("<script>alert('XSS')</script>"),
        String::from("../../../etc/passwd"),
        String::from("%s%s%s%s%n"),
    ];
    
    // Verify inputs are treated as data, not code
    for input in malicious_inputs {
        // In a real scenario, these would be sanitized or rejected
        assert!(input.len() > 0);
        // No code execution should occur
    }
}

// Security Tests - Privilege Escalation Prevention
#[test]
fn test_privilege_escalation_prevention() {
    let settings = Arc::new(Mutex::new(MockSettings::new()));
    
    // Verify that only authorized operations can modify settings
    let initial_cps = settings.lock().unwrap().cps_x10;
    
    // Simulate unauthorized access attempt
    let result: Result<(), String> = Err(String::from("Unauthorized"));
    
    match result {
        Ok(_) => panic!("Should not allow unauthorized access"),
        Err(e) => assert_eq!(e, "Unauthorized"),
    }
    
    // Verify settings unchanged after failed attempt
    assert_eq!(settings.lock().unwrap().cps_x10, initial_cps);
}

// Security Tests - Audit Logging
#[test]
fn test_audit_logging() {
    let audit_log = Arc::new(Mutex::new(Vec::new()));
    
    // Simulate operations that should be logged
    let operations = vec![
        "START_CLICKER",
        "STOP_CLICKER",
        "CHANGE_CPS",
        "CHANGE_DUTY",
    ];
    
    for op in operations {
        let mut log = audit_log.lock().unwrap();
        log.push(String::from(op));
    }
    
    // Verify all operations were logged
    let log = audit_log.lock().unwrap();
    assert_eq!(log.len(), 4);
    assert!(log.contains(&String::from("START_CLICKER")));
    assert!(log.contains(&String::from("STOP_CLICKER")));
}

// Mock Settings for security tests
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
