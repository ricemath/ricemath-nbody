//! Tell if this processor has an x86-64 level: `cpu <baseline|x86-64-v3|x86-64-v4>`.
//! Exit 0 when the processor has the level, 1 when it does not, 2 for a bad argument.

#[cfg(target_arch = "x86_64")]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(target_arch = "x86_64"))]
fn has_v3() -> bool {
    false
}

#[cfg(not(target_arch = "x86_64"))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let code = match level.as_str() {
        "baseline" => 0,
        "x86-64-v3" => i32::from(!has_v3()),
        "x86-64-v4" => i32::from(!has_v4()),
        _ => 2,
    };
    std::process::exit(code);
}
