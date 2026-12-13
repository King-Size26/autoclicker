# Testing Guide

This document describes the comprehensive test suite for the Autoclicker application.

## Test Structure

The test suite is organized into several categories:

### 1. Unit Tests (`tests/unit_tests.rs`)
- **Purpose**: Test individual components in isolation
- **Coverage**: 
  - CPS calculation logic
  - Duty cycle calculations
  - Button type validation
  - Running state management
  - Click counter operations
  - Timing calculations
  - Hold/Rest time calculations
  - Boundary value testing

### 2. Integration Tests (`tests/integration_tests.rs`)
- **Purpose**: Test component interactions and workflows
- **Coverage**:
  - Worker thread lifecycle management
  - Multiple workers independence
  - Settings update propagation
  - Concurrent settings access
  - Timing accuracy verification
  - State transitions
  - Error handling
  - Resource cleanup
  - Timeout handling
  - Circuit breaker pattern

### 3. E2E Tests (`tests/e2e_tests.rs`)
- **Purpose**: Test complete end-to-end workflows
- **Coverage**:
  - Complete clicker workflow simulation
  - Dual clicker independence
  - Settings changes during runtime
  - Rapid start/stop cycles
  - Error recovery
  - Resource cleanup after workflow
  - High load scenarios
  - State persistence across operations

### 4. Security Tests (`tests/security_tests.rs`)
- **Purpose**: Test security aspects and vulnerability prevention
- **Coverage**:
  - Input validation (CPS, duty cycle, button type)
  - Race condition prevention
  - Deadlock prevention
  - Resource exhaustion prevention
  - State corruption prevention
  - Memory safety
  - Injection prevention
  - Privilege escalation prevention
  - Audit logging

### 5. Load/Stress Tests (`tests/load_stress_tests.rs`)
- **Purpose**: Test system behavior under high load and stress
- **Coverage**:
  - High CPS stress test
  - Multiple workers stress test
  - Rapid settings changes stress test
  - Memory pressure test
  - Thread exhaustion test
  - Sustained load (soak) test
  - Recovery after stress
  - Concurrent access under load

### 6. Performance Benchmarks (`benches/performance_benchmarks.rs`)
- **Purpose**: Measure performance of critical operations
- **Coverage**:
  - CPS calculation performance
  - Duty cycle calculation performance
  - Timing loop performance
  - Atomic operations performance
  - Mutex operations performance
  - Thread spawn performance
  - Settings clone performance
  - Click counter increment performance
  - State check performance
  - Combined operations performance

## Property-Based Testing

The test suite uses **proptest** for property-based testing, which automatically generates test cases to verify:

- CPS range validation (1-100)
- Duty cycle range validation (1-100%)
- Button type validation (0-2)
- Timing consistency
- Counter monotonicity

## Running Tests

### Run All Tests
```powershell
.\run_tests.ps1
```

### Run Specific Test Categories

#### Unit Tests Only
```powershell
cargo test --test unit_tests
```

#### Integration Tests Only
```powershell
cargo test --test integration_tests
```

#### All Tests
```powershell
cargo test
```

### Run Benchmarks
```powershell
cargo bench
```

## Test Framework

- **proptest**: Property-based testing framework for Rust
- **criterion**: Statistics-driven benchmarking library
- **Standard Rust test framework**: Built-in testing support

## Test Coverage

### Current Coverage Areas
- ✅ Core calculation logic (CPS, duty cycle)
- ✅ State management (running, paused, stopped)
- ✅ Thread safety and concurrency
- ✅ Timing accuracy
- ✅ Error handling
- ✅ Resource cleanup
- ✅ Performance benchmarks
- ✅ End-to-end workflows
- ✅ Security and vulnerability prevention
- ✅ Load and stress testing

### Test Categories Implemented
1. **Unit Tests**: 13 tests covering core functionality
2. **Integration Tests**: 10 tests covering component interactions
3. **E2E Tests**: 8 tests covering complete workflows
4. **Security Tests**: 11 tests covering security aspects
5. **Load/Stress Tests**: 8 tests covering high load scenarios
6. **Property-Based Tests**: 4 property tests for validation
7. **Performance Benchmarks**: 10 benchmarks for critical operations

**Total: 54 tests + 10 benchmarks**

## Writing New Tests

### Unit Test Example
```rust
#[test]
fn test_new_feature() {
    let settings = MockSettings::new();
    
    // Test logic here
    assert_eq!(expected, actual);
}
```

### Property-Based Test Example
```rust
proptest! {
    #[test]
    fn test_property_validation(value in 1..=100u32) {
        let result = process_value(value);
        prop_assert!(result >= 0 && result <= 100);
    }
}
```

### Integration Test Example
```rust
#[test]
fn test_workflow_integration() {
    // Setup
    let worker = spawn_worker();
    
    // Execute workflow
    worker.start();
    thread::sleep(Duration::from_millis(100));
    worker.stop();
    
    // Verify results
    assert!(worker.is_stopped());
}
```

### Benchmark Example
```rust
fn bench_new_feature(c: &mut Criterion) {
    c.bench_function("new_feature", |b| {
        b.iter(|| {
            // Code to benchmark
            black_box(operation())
        })
    });
}
```

## Best Practices

1. **Isolation**: Each test should be independent and not rely on other tests
2. **Clarity**: Test names should clearly describe what is being tested
3. **Coverage**: Aim for high test coverage of critical paths
4. **Performance**: Keep tests fast; use benchmarks for performance-critical code
5. **Maintenance**: Update tests when adding new features or fixing bugs

## Continuous Integration

Tests should be run:
- Before every commit
- In CI/CD pipeline
- Before releases
- After dependency updates

## Troubleshooting

### Tests Failing
1. Check if all dependencies are installed: `cargo build`
2. Verify test environment: `cargo test --verbose`
3. Check for race conditions in concurrent tests

### Benchmarks Not Running
1. Ensure criterion is installed: `cargo install cargo-criterion`
2. Check benchmark file syntax: `cargo bench --no-run`

### Property Tests Failing
1. Verify property constraints are correct
2. Check if generated test cases are valid
3. Review proptest configuration

## Future Enhancements

Planned test additions:
- [x] E2E tests with actual GUI interaction
- [x] Security tests (input validation, injection prevention)
- [x] Load and stress testing
- [x] Soak/endurance testing
- [ ] Compatibility testing across Windows versions
- [ ] Localization testing
- [ ] Dependency security scanning
- [ ] Regression test suite
- [ ] Contract tests for API boundaries

## Resources

- [Rust Testing Guide](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [proptest Documentation](https://docs.rs/proptest/)
- [criterion Documentation](https://docs.rs/criterion/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
