Plan: add src/simd/aarch64.rs (NEON, vmulq/vaddq, no fma), wire in mod.rs, gate steps (require_tool qemu/cross gcc/target; clippy+qemu test). Reason: task part 3.
Wrote aarch64.rs, wiring, gate steps, test. qemu run needs approval, not run here.
