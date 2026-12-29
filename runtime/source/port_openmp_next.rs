//! Rust-only lowering of the original explicit OpenMP flush.
pub fn flush() {
    std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
}
