use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
struct Watch;
#[global_allocator]
static GLOBAL: Watch = Watch;
static WATCHED: AtomicUsize = AtomicUsize::new(0);
static RELEASED: AtomicUsize = AtomicUsize::new(0);
static CAP: AtomicUsize = AtomicUsize::new(0);
static ALIGN: AtomicUsize = AtomicUsize::new(0);
// SAFETY: forward each operation unchanged to System. Instrumentation uses
// only nonallocating atomics in this single-threaded probe.
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if WATCHED
            .compare_exchange(p.addr(), 0, SeqCst, SeqCst)
            .is_ok()
        {
            CAP.store(l.size(), SeqCst);
            ALIGN.store(l.align(), SeqCst);
            RELEASED.fetch_add(1, SeqCst);
        }
        System.dealloc(p, l);
    }
}
fn watch(s: &String) {
    assert!(s.capacity() > 0);
    RELEASED.store(0, SeqCst);
    WATCHED.store(s.as_ptr().addr(), SeqCst);
}
fn check(cap: usize) {
    assert_eq!(RELEASED.load(SeqCst), 1);
    assert_eq!(CAP.load(SeqCst), cap);
    assert_eq!(ALIGN.load(SeqCst), 1);
}
fn main() {
    for n in 1..=4096 {
        let mut source = String::with_capacity(n + 19);
        source.extend(std::iter::repeat_n('a', n));
        let mut copy = std::hint::black_box(&source).clone();
        assert_eq!(source, copy);
        assert_ne!(source.as_ptr(), copy.as_ptr());
        copy.replace_range(n - 1..n, "b");
        assert_eq!(source.as_bytes()[n - 1], b'a');
        let (first, last) = if n % 2 == 0 {
            (source, copy)
        } else {
            (copy, source)
        };
        let c = first.capacity();
        watch(&first);
        drop(first);
        check(c);
        assert_eq!(last.as_bytes()[n - 1], if n % 2 == 0 { b'b' } else { b'a' });
        let c = last.capacity();
        watch(&last);
        drop(last);
        check(c);
    }
}
