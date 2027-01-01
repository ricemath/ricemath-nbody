//! Counts heap requests on the calling thread with a counting global allocator.
//!
//! In the default build (feature `std`) each integrator makes a fixed number of heap requests
//! that does not grow with `steps`; without `std` it makes none. Every other function tested
//! here makes none in either build.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::Cell;
use ricemath_nbody::{
    Error, accelerations, energy, leapfrog_dkd, leapfrog_kdk, leapfrog_kdk_compensated, suzuki4,
    suzuki6, triple_jump6, triple_jump8, yoshida4, yoshida6,
};
use std::alloc::System;

struct Counting;

std::thread_local! {
    // Constant initialization and no destructor keep counter access allocation-free.
    static REQUESTS: Cell<usize> = const { Cell::new(0) };
}

fn record_request() {
    // Allocations during thread teardown can outlive thread-local storage.
    let _ = REQUESTS.try_with(|count| count.set(count.get() + 1));
}

// SAFETY: every method forwards its arguments unchanged to `System`, which upholds the
// `GlobalAlloc` contract; the counter is thread-local and does not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_request();
        // SAFETY: the caller's layout is passed unchanged to `System::alloc`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` and `layout` come from the caller under the `GlobalAlloc` contract.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_request();
        // SAFETY: the arguments are passed unchanged to `System::realloc`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

const MU: [f64; 3] = [1.0, 0.5, 0.25];
const POS: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]];
const VEL: [[f64; 3]; 3] = [[0.0, 0.5, 0.0], [-0.5, 0.0, 0.0], [0.0, 0.0, 0.1]];
const SOFTENING: f64 = 0.1;
const DT: f64 = 0.01;

type Step = fn(
    &[f64],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    &mut [[f64; 3]],
    f64,
    f64,
    u32,
) -> Result<(), Error>;

/// Runs `f` and returns its calling-thread heap requests, with its result.
fn requests<R>(f: impl FnOnce() -> R) -> (usize, R) {
    let before = REQUESTS.with(Cell::get);
    let out = f();
    (REQUESTS.with(Cell::get) - before, out)
}

/// Heap requests of one call of a three-argument-array integrator with `steps` steps.
fn count_step(step: Step, steps: u32) -> usize {
    let (mut pos, mut vel) = (POS, VEL);
    let mut acc = [[0.0; 3]; 3];
    let (n, out) = requests(|| step(&MU, &mut pos, &mut vel, &mut acc, SOFTENING, DT, steps));
    assert!(out.is_ok(), "integrator failed for {steps} steps");
    n
}

/// Heap requests of one call of the compensated leapfrog with `steps` steps.
fn count_compensated(steps: u32) -> usize {
    let (mut pos, mut vel) = (POS, VEL);
    let mut acc = [[0.0; 3]; 3];
    let mut pos_c = [[0.0; 3]; 3];
    let mut vel_c = [[0.0; 3]; 3];
    let (n, out) = requests(|| {
        leapfrog_kdk_compensated(
            &MU,
            &mut pos,
            &mut vel,
            &mut acc,
            (&mut pos_c, &mut vel_c),
            SOFTENING,
            DT,
            steps,
        )
    });
    assert!(out.is_ok(), "compensated leapfrog failed for {steps} steps");
    n
}

fn check_integrator(name: &str, count: impl Fn(u32) -> usize) {
    let few = count(1);
    let many = count(1000);
    assert_eq!(few, many, "{name}: heap requests grow with steps");
    if cfg!(feature = "std") {
        assert!(
            few > 0,
            "{name}: the default build copies the state, so it must request memory"
        );
    } else {
        assert_eq!(
            few, 0,
            "{name}: without std the integrator must make no heap request"
        );
    }
}

#[test]
fn heap_requests_match_the_documented_contract() {
    let integrators: [(&str, Step); 8] = [
        ("leapfrog_kdk", leapfrog_kdk::<f64>),
        ("leapfrog_dkd", leapfrog_dkd::<f64>),
        ("yoshida4", yoshida4::<f64>),
        ("yoshida6", yoshida6::<f64>),
        ("triple_jump6", triple_jump6::<f64>),
        ("triple_jump8", triple_jump8::<f64>),
        ("suzuki4", suzuki4::<f64>),
        ("suzuki6", suzuki6::<f64>),
    ];
    for (name, step) in integrators {
        check_integrator(name, |steps| count_step(step, steps));
    }
    check_integrator("leapfrog_kdk_compensated", count_compensated);

    // Non-integrators: no heap request in either build.
    let mut acc = [[0.0; 3]; 3];
    let (n, out) = requests(|| accelerations(&MU, &POS, SOFTENING, &mut acc));
    assert!(out.is_ok());
    assert_eq!(n, 0, "accelerations must not allocate");

    let (n, out) = requests(|| energy(&MU, &POS, &VEL, SOFTENING));
    assert!(out.is_ok());
    assert_eq!(n, 0, "energy must not allocate");
}

#[test]
fn requests_ignore_allocations_on_other_threads() {
    let begin = std::sync::Barrier::new(2);
    let end = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            begin.wait();
            core::hint::black_box(vec![0_u8; 64]);
            end.wait();
        });
        let (n, ()) = requests(|| {
            begin.wait();
            end.wait();
        });
        worker.join().unwrap();
        assert_eq!(n, 0, "another thread's allocation must not be counted");
    });
}

#[test]
fn requests_count_local_allocations_and_reallocations() {
    let (n, values) = requests(|| {
        let mut values = Vec::<u8>::with_capacity(1);
        values.push(1);
        values.reserve(64);
        core::hint::black_box(values)
    });
    assert_eq!(n, 2, "count both allocation and reallocation");
    assert_eq!(values.len(), 1);
}
