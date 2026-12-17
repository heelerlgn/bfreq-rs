use bfreq::{format_byte, ByteFrequency};

#[test]
fn empty_input_has_zero_entropy() {
    let frequency = ByteFrequency::from_bytes(&[]);
    assert_eq!(frequency.total(), 0);
    assert_eq!(frequency.distinct_count(), 0);
    assert_eq!(frequency.entropy(), 0.0);
    assert!(frequency.top(4).is_empty());
}

#[test]
fn counts_each_byte_value() {
    let frequency = ByteFrequency::from_bytes(&[97, 97, 98, 0, 99]);
    assert_eq!(frequency.total(), 5);
    assert_eq!(frequency.count(97), 2);
    assert_eq!(frequency.count(0), 1);
    assert_eq!(frequency.distinct_count(), 4);
}

#[test]
fn uniform_two_symbols_have_one_bit_entropy() {
    let frequency = ByteFrequency::from_bytes(&[0, 1, 0, 1]);
    let entropy = frequency.entropy();
    assert!((entropy - 1.0).abs() < 1e-12);
}

#[test]
fn top_orders_by_count_then_byte() {
    let frequency = ByteFrequency::from_bytes(&[9, 9, 3, 3, 7]);
    let top = frequency.top(2);
    assert_eq!(top.len(), 2);
    assert_eq!(top[0].byte, 3);
    assert_eq!(top[0].count, 2);
    assert_eq!(top[1].byte, 9);
    assert_eq!(top[1].count, 2);
}

#[test]
fn formats_control_and_printable_bytes() {
    assert_eq!(format_byte(10), "lf");
    assert_eq!(format_byte(32), "space");
    assert_eq!(format_byte(b'Z'), "'Z'");
    assert_eq!(format_byte(0), "0x00");
}

#[test]
fn probabilities_sum_to_one() {
    let frequency = ByteFrequency::from_bytes(&[1, 1, 2, 3, 3, 3]);
    let sum: f64 = frequency.top(256).iter().map(|row| row.probability).sum();
    assert!((sum - 1.0).abs() < 1e-12);
}
