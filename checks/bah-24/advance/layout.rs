use std::alloc::Layout;
use veyra::Token;
fn main() {
    assert_eq!(size_of::<Token>(), 40);
    assert_eq!(align_of::<Token>(), 8);
    let limit = isize::MAX as usize / size_of::<Token>();
    assert_eq!(limit + 1, 230584300921369396);
    for n in [0, 1, limit - 1, limit] {
        let l = Layout::array::<Token>(n).unwrap();
        assert_eq!(l.size(), 40 * n);
        assert_eq!(l.align(), 8);
    }
    for n in [limit + 1, usize::MAX] {
        assert!(Layout::array::<Token>(n).is_err());
    }
}
