use super::{CALL_PENALTY, within_threshold};

#[test]
fn single_call_scan_is_lazy() {
    let unexpected = || panic!("irrelevant call scan");
    assert!(within_threshold(0, 0, unexpected));
    assert!(within_threshold(usize::MAX, usize::MAX, unexpected));
    assert!(!within_threshold(CALL_PENALTY + 1, 0, unexpected));
    assert!(!within_threshold(usize::MAX, 0, unexpected));
}

#[test]
fn single_call_decisions_match_eager_bonus() {
    for threshold in [0, 1, 30, 50, 100, usize::MAX - 1, usize::MAX] {
        for single in [false, true] {
            for cost in 0..=160 {
                let expected = usize::saturating_sub(cost, if single { CALL_PENALTY } else { 0 });
                assert_eq!(within_threshold(cost, threshold, || single), expected <= threshold);
            }
            assert_eq!(within_threshold(usize::MAX, usize::MAX - 1, || single), single);
        }
    }
}
