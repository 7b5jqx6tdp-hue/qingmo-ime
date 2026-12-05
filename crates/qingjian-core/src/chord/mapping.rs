//! 固定墨奇 c7c6de7 的镜像映射，按上游字母表排序后做前缀／后缀替换；不引入正则运行时。

/// 上游 alphabet 去除重复标点后的顺序。
const ORDER: &str = "aqzswxdecfrvgtbhynjumki,lo.;p'/";

pub(super) const LEFT: [(&str, char); 11] = [
    ("at", 'y'),
    ("ar", 'u'),
    ("ae", 'i'),
    ("aw", 'o'),
    ("qf", 'p'),
    ("as", 'l'),
    ("ad", 'k'),
    ("af", 'j'),
    ("ag", 'h'),
    ("ac", 'm'),
    ("av", 'n'),
];

pub(super) const RIGHT: [(&str, char); 15] = [
    ("jp", 'q'),
    ("jo", 'w'),
    ("ji", 'e'),
    ("ul", 'r'),
    ("yl", 't'),
    ("l;", 's'),
    ("kl", 'd'),
    ("jk", 'f'),
    ("hl", 'g'),
    ("mk", 'z'),
    ("nk", 'x'),
    ("ml", 'c'),
    ("nl", 'v'),
    ("ni", 'b'),
    (";", 'a'),
];

pub(super) fn accepts(c: char) -> bool {
    ORDER.contains(c)
}

pub(super) fn translate(raw: &str) -> Option<String> {
    let mut keys: Vec<char> = raw.chars().collect();
    if keys.iter().any(|c| !accepts(*c)) {
        return None;
    }
    keys.sort_by_key(|c| ORDER.find(*c).unwrap_or(usize::MAX));
    keys.dedup();
    let ordered: String = keys.into_iter().collect();
    let mut rest = ordered.as_str();
    let left = LEFT
        .iter()
        .find_map(|(prefix, key)| rest.strip_prefix(prefix).map(|tail| (*key, tail)));
    let mut output = String::new();
    if let Some((key, tail)) = left {
        output.push(key);
        rest = tail;
    }
    let right = RIGHT
        .iter()
        .find_map(|(suffix, key)| rest.strip_suffix(suffix).map(|head| (*key, head)));
    if let Some((key, head)) = right {
        output.push_str(head);
        output.push(key);
    } else {
        output.push_str(rest);
    }
    if left.is_none() && right.is_none() {
        return None;
    }
    (output.len() <= 2 && output.bytes().all(|b| b.is_ascii_lowercase())).then_some(output)
}
