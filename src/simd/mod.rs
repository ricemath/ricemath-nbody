//! Runtime selection. The build-time environment hook forces scalar tests.
#[cfg(target_arch = "x86_64")]
mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    return option_env!("RICEMATH_NBODY_FORCE_SCALAR").is_none()
        && std::is_x86_feature_detected!("avx2");
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}

#[cfg(target_arch = "x86_64")]
pub(crate) use x86_64::{pair, weights};
