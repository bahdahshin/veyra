use std::{
    cell::RefCell,
    panic::{catch_unwind, AssertUnwindSafe},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Visit(u8),
    Error,
    Unwind,
    Release,
    DropOwner,
    Complete,
}
use Event::*;
type Log = RefCell<Vec<Event>>;
struct Owner<'a>(Vec<u8>, &'a Log);
impl Drop for Owner<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(DropOwner)
    }
}
struct Loan<'a>(&'a [u8], &'a Log);
impl Drop for Loan<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(Release)
    }
}
fn visit(xs: &[u8], mut callback: impl FnMut(usize, u8) -> Result<(), ()>) -> Result<(), ()> {
    for (i, x) in xs.iter().enumerate() {
        callback(i, *x)?;
    }
    Ok(())
}
fn replay(src: &str, cut: usize, unwind: bool) -> Vec<Event> {
    let mut trace = vec![];
    let mut pc = 0;
    loop {
        if pc == src.len() {
            trace.push(Complete);
            break;
        }
        trace.push(Visit(src.as_bytes()[pc]));
        if pc == cut {
            trace.push(if unwind { Unwind } else { Error });
            break;
        }
        pc += 1;
    }
    trace.extend([Release, DropOwner]);
    trace
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for s in ["", "// λ\nfn f()", "--output 配置", "-o"] {
        for cut in 0..=s.len() {
            for unwind in [false, true] {
                let events = Log::default();
                let run = catch_unwind(AssertUnwindSafe(|| {
                    let storage = Owner(s.as_bytes().to_vec(), &events);
                    let loan = Loan(&storage.0, &events);
                    visit(loan.0, |i, b| {
                        events.borrow_mut().push(Visit(b));
                        if cut == i {
                            if unwind {
                                events.borrow_mut().push(Unwind);
                                panic!("cut")
                            }
                            events.borrow_mut().push(Error);
                            return Err(());
                        }
                        Ok(())
                    })?;
                    events.borrow_mut().push(Complete);
                    Ok::<(), ()>(())
                }));
                assert_eq!(run.is_err(), unwind && cut < s.len());
                assert_eq!(matches!(run, Ok(Ok(()))), cut == s.len());
                assert_eq!(events.into_inner(), replay(s, cut, unwind));
            }
        }
    }
}
