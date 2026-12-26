mod observer {
    use super::{lex, Parser};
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

    pub fn run() {
        std::panic::set_hook(Box::new(|_| {}));
        for fail in [false, true] {
            for n in [1, 2, 31, 1024] {
                let word = "a".repeat(n);
                let mut p = Parser {
                    tokens: lex(&word).unwrap(),
                    i: 0,
                };
                let mut cap = 0;
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let result = p.expect(&word).unwrap();
                    cap = result.text.capacity();
                    watch(&result.text);
                    if fail {
                        panic!("after transfer");
                    }
                    drop(result);
                }));
                assert_eq!(outcome.is_err(), fail);
                check(cap);
                assert_eq!(p.tokens[0].text, word);
                let cap = p.tokens[0].text.capacity();
                watch(&p.tokens[0].text);
                drop(p);
                check(cap);
            }
        }
    }
}
fn main() {
    observer::run();
}
