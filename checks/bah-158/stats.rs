fn stats(mut t: [u64; 7]) -> (u64, u64, u64) {
    t.sort_unstable();
    let mid = t[3];
    let mut mad = t.map(|x| x.abs_diff(mid));
    mad.sort_unstable();
    (
        mid,
        mad[3],
        mid.checked_add(mad[3].checked_mul(6).unwrap().max(mid / 10))
            .unwrap(),
    )
}
#[test]
fn outliers() {
    assert_eq!(stats([100, 100, 100, 100, 100, 100, 500]).2, 110);
    assert_eq!(stats([1, 2, 3, 4, 5, 6, 7]).2, 16);
}
