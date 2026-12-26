use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use veyra::Token;

struct Owned<'a>(Token, &'a Cell<usize>);
impl Drop for Owned<'_> {
    fn drop(&mut self) {
        self.1.set(self.1.get() + 1);
    }
}

fn main() {
    // This process deliberately triggers one caught panic per input.
    std::panic::set_hook(Box::new(|_| {}));
    for text in ["", "λ", "longer than a machine word"] {
        for route in 0..3 {
            let source_drops = Cell::new(0);
            let clone_drops = Cell::new(0);
            let source = Owned(
                Token {
                    text: text.to_owned(),
                    line: 3,
                    column: 7,
                },
                &source_drops,
            );
            let result = catch_unwind(AssertUnwindSafe(|| {
                let cloned = Owned(source.0.clone(), &clone_drops);
                if !text.is_empty() && source.0.text.as_ptr() == cloned.0.text.as_ptr() {
                    return Err("aliased");
                }
                match route {
                    0 => Ok(Some(cloned)),
                    1 => Ok(None),
                    _ => panic!("injected after clone"),
                }
            }));
            assert_eq!(result.is_err(), route == 2);
            if let Ok(outcome) = result {
                let value = outcome.unwrap();
                assert_eq!(value.is_some(), route == 0);
                assert_eq!(clone_drops.get(), usize::from(route != 0));
                drop(value);
            }
            assert_eq!(source.0.text, text);
            assert_eq!(source_drops.get(), 0);
            assert_eq!(clone_drops.get(), 1);
            drop(source);
            assert_eq!(source_drops.get(), 1);
        }
    }
}
