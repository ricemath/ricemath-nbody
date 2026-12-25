# Method notes: batch kernel name (src/batch/kernel.rs)

## batch_kernel
Returns the name of the kernel that the batch functions use, as a static string. It calculates nothing. Steps: when the crate is built with the feature `simd` and the run-time test `simd::available()` is true, it returns `"neon"` on aarch64 and `"avx2"` on other targets; in every other case it returns `"scalar"`. There is no range and no error. It is a definition: the name is chosen by the rule above.
