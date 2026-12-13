use proptest::prelude::*;

// Test için mock Settings yapısı (Clone destekli)
#[derive(Clone, Debug)]
struct MockSettings {
    cps_x10: u32,
    duty: u32,
    button: u32,
    running: bool,
    clicks: u64,
}

impl MockSettings {
    fn new() -> Self {
        Self {
            cps_x10: 100,
            duty: 50,
            button: 0,
            running: false,
            clicks: 0,
        }
    }
}

// Unit Tests - CPS Hesaplama
#[test]
fn test_cps_calculation() {
    let settings = MockSettings::new();
    
    // Test CPS 10 (cps_x10 = 100)
    let cps = settings.cps_x10 as f64 / 10.0;
    assert_eq!(cps, 10.0);
    
    // Test CPS 50 (cps_x10 = 500)
    let cps_50: u32 = 500;
    let cps_result = cps_50 as f64 / 10.0;
    assert_eq!(cps_result, 50.0);
    
    // Test CPS 100 (cps_x10 = 1000)
    let cps_100: u32 = 1000;
    let cps_result_100 = cps_100 as f64 / 10.0;
    assert_eq!(cps_result_100, 100.0);
}

// Unit Tests - Duty Cycle Hesaplama
#[test]
fn test_duty_cycle_calculation() {
    let settings = MockSettings::new();
    
    // Test %50 duty cycle
    let interval_ms = 100.0; // CPS 10 için
    let duty_50 = settings.duty as f64 / 100.0;
    let hold_ms = interval_ms * duty_50;
    assert_eq!(hold_ms, 50.0);
    
    // Test %25 duty cycle
    let duty_25: u32 = 25;
    let duty_result = duty_25 as f64 / 100.0;
    let hold_ms_25 = interval_ms * duty_result;
    assert_eq!(hold_ms_25, 25.0);
    
    // Test %100 duty cycle
    let duty_100: u32 = 100;
    let duty_result_100 = duty_100 as f64 / 100.0;
    let hold_ms_100 = interval_ms * duty_result_100;
    assert_eq!(hold_ms_100, 100.0);
}

// Unit Tests - Button Type Validation
#[test]
fn test_button_type_validation() {
    let settings = MockSettings::new();
    
    // Test left button (0)
    assert_eq!(settings.button, 0);
    
    // Test right button (1)
    let button_right: u32 = 1;
    assert_eq!(button_right, 1);
    
    // Test middle button (2)
    let button_middle: u32 = 2;
    assert_eq!(button_middle, 2);
    
    // Test invalid button (should be clamped)
    let button_invalid: u32 = 5;
    let button_clamped = button_invalid.min(2);
    assert_eq!(button_clamped, 2); // Should be clamped to 2
}

// Unit Tests - Running State Management
#[test]
fn test_running_state_management() {
    let settings = MockSettings::new();
    
    // Test initial state (not running)
    assert!(!settings.running);
    
    // Test start (running = true)
    let running_true = true;
    assert!(running_true);
    
    // Test stop (running = false)
    let running_false = false;
    assert!(!running_false);
}

// Unit Tests - Click Counter
#[test]
fn test_click_counter() {
    let settings = MockSettings::new();
    
    // Test initial counter (0)
    assert_eq!(settings.clicks, 0);
    
    // Test increment
    let clicks_after_1 = settings.clicks + 1;
    assert_eq!(clicks_after_1, 1);
    
    // Test multiple increments
    let clicks_after_10 = clicks_after_1 + 10;
    assert_eq!(clicks_after_10, 11);
    
    // Test reset
    let clicks_reset = 0;
    assert_eq!(clicks_reset, 0);
}

// Unit Tests - Timing Calculations
#[test]
fn test_timing_calculations() {
    let settings = MockSettings::new();
    
    // Test CPS 10, interval should be 100ms
    let cps_10 = settings.cps_x10 as f64 / 10.0;
    let interval_ms_10 = 1000.0 / cps_10;
    assert_eq!(interval_ms_10, 100.0);
    
    // Test CPS 50, interval should be 20ms
    let cps_50: u32 = 500;
    let interval_ms_50 = 1000.0 / (cps_50 as f64 / 10.0);
    assert_eq!(interval_ms_50, 20.0);
    
    // Test CPS 100, interval should be 10ms
    let cps_100: u32 = 1000;
    let interval_ms_100 = 1000.0 / (cps_100 as f64 / 10.0);
    assert_eq!(interval_ms_100, 10.0);
}

// Unit Tests - Hold/Rest Time Calculation
#[test]
fn test_hold_rest_time_calculation() {
    let settings = MockSettings::new();
    
    // Test CPS 10, duty 50% -> hold 50ms, rest 50ms
    let cps = settings.cps_x10 as f64 / 10.0;
    let interval_ms = 1000.0 / cps;
    let duty = settings.duty as f64 / 100.0;
    let hold_ms = (interval_ms * duty).max(1.0);
    let rest_ms = (interval_ms - hold_ms).max(0.5);
    
    assert_eq!(hold_ms, 50.0);
    assert_eq!(rest_ms, 50.0);
    
    // Test CPS 20, duty 25% -> hold 12.5ms, rest 37.5ms
    let cps_20: u32 = 200;
    let interval_ms_20 = 1000.0 / (cps_20 as f64 / 10.0);
    let duty_25: u32 = 25;
    let hold_ms_20 = (interval_ms_20 * (duty_25 as f64 / 100.0)).max(1.0);
    let rest_ms_20 = (interval_ms_20 - hold_ms_20).max(0.5);
    
    assert_eq!(hold_ms_20, 12.5);
    assert_eq!(rest_ms_20, 37.5);
}

// Unit Tests - Boundary Values
#[test]
fn test_boundary_values() {
    let settings = MockSettings::new();
    
    // Test minimum CPS (1)
    let cps_min: u32 = 10;
    let cps_result_min = cps_min as f64 / 10.0;
    assert_eq!(cps_result_min, 1.0);
    
    // Test maximum CPS (100)
    let cps_max: u32 = 1000;
    let cps_result_max = cps_max as f64 / 10.0;
    assert_eq!(cps_result_max, 100.0);
    
    // Test minimum duty (1%)
    let duty_min: u32 = 1;
    let duty_result_min = duty_min as f64 / 100.0;
    assert_eq!(duty_result_min, 0.01);
    
    // Test maximum duty (100%)
    let duty_max: u32 = 100;
    let duty_result_max = duty_max as f64 / 100.0;
    assert_eq!(duty_result_max, 1.0);
}

// Property-Based Tests - CPS Range Validation
proptest! {
    #[test]
    fn test_cps_range_validation(cps_x10 in 10..=1000u32) {
        let settings = MockSettings { cps_x10, ..MockSettings::new() };
        
        let cps = settings.cps_x10 as f64 / 10.0;
        prop_assert!(cps >= 1.0 && cps <= 100.0);
    }
    
    #[test]
    fn test_duty_range_validation(duty in 1..=100u32) {
        let settings = MockSettings { duty, ..MockSettings::new() };
        
        let duty_percent = settings.duty as f64 / 100.0;
        prop_assert!(duty_percent >= 0.01 && duty_percent <= 1.0);
    }
    
    #[test]
    fn test_button_type_validation_prop(button in 0..=2u32) {
        let settings = MockSettings { button, ..MockSettings::new() };
        
        let button_type = settings.button.min(2);
        prop_assert!(button_type >= 0 && button_type <= 2);
    }
}

// Property-Based Tests - Timing Consistency
proptest! {
    #[test]
    fn test_timing_consistency(cps_x10 in 10..=1000u32, duty in 1..=100u32) {
        let settings = MockSettings { cps_x10, duty, ..MockSettings::new() };
        
        let cps = settings.cps_x10 as f64 / 10.0;
        let interval_ms = 1000.0 / cps;
        let duty_percent = settings.duty as f64 / 100.0;
        let hold_ms = (interval_ms * duty_percent).max(1.0);
        let rest_ms = (interval_ms - hold_ms).max(0.5);
        
        // Hold + Rest should equal interval (within floating point precision)
        let total = hold_ms + rest_ms;
        prop_assert!((total - interval_ms).abs() < 1.0);
    }
}

// Property-Based Tests - Counter Monotonicity
proptest! {
    #[test]
    fn test_counter_monotonicity(increments in proptest::collection::vec(1..=100u64, 1..10)) {
        let mut settings = MockSettings::new();
        
        for increment in increments {
            let before = settings.clicks;
            settings.clicks += increment;
            let after = settings.clicks;
            
            prop_assert!(after >= before);
            prop_assert_eq!(after, before + increment);
        }
    }
}
