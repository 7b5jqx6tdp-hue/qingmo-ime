//! 与固定提交的原始 C++ double 输出对照，容差在生成夹具前固定。

use qingjian_core::{DynamicEntry, ranking::dynamics};

#[test]
fn matches_pinned_cpp_dynamics() {
    for line in include_str!("reference/librime/dynamics.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let (kind, values) = line.split_once('\t').unwrap();
        let v: Vec<f64> = values.split('\t').map(|n| n.parse().unwrap()).collect();
        let actual = match kind {
            "d" => dynamics::advance(v[0], v[1] as u64, v[2], v[3] as u64),
            "p" => dynamics::probability(v[0], v[1], v[2] as u64, v[3]),
            _ => panic!("unknown fixture"),
        };
        assert!(
            (actual - v[4]).abs() <= 1e-12 + 1e-12 * v[4].abs(),
            "{line}: Rust={actual:.17e}"
        );
    }
}

#[test]
fn updates_distinguish_confirm_component_delete_and_revive() {
    let mut entry = DynamicEntry::seed(0, 0);
    entry.update(1, 1);
    assert_eq!(entry.commits, 1);
    assert_eq!(entry.activity, 1.0);
    entry.update(0, 1);
    assert_eq!(entry.commits, 1);
    assert!((entry.activity - 1.1).abs() < 1e-12);
    entry.update(1, 2);
    assert!((entry.activity - (1.0 + 1.1 * (-0.005_f64).exp())).abs() < 1e-12);
    entry.update(-1, 2);
    assert_eq!(entry.commits, -2);
    assert_eq!(entry.weight(3), None);
    entry.update(-1, 2);
    assert_eq!(entry.commits, -1);
    entry.update(1, 3);
    assert_eq!(entry.commits, 2);
    assert!(entry.weight(4).is_some());
    assert!(entry.weight(1_000_000).is_none(), "上游极小活跃度淘汰阈值");
}

#[test]
fn system_weight_matches_compiler_and_lookup_offsets() {
    for frequency in [0, 1, 100, 510349, u32::MAX] {
        let raw = if frequency == 0 {
            f64::EPSILON
        } else {
            f64::from(frequency)
        };
        assert_eq!(dynamics::system_weight(frequency), raw.ln() - 1e8_f64.ln());
    }
}
