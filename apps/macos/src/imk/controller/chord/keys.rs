//! macOS ANSI 物理键到墨奇 QWERTY 键名，不从松键事件猜字符。

pub(super) fn character(code: u16) -> Option<char> {
    Some(match code {
        0 => 'a',
        1 => 's',
        2 => 'd',
        3 => 'f',
        4 => 'h',
        5 => 'g',
        6 => 'z',
        7 => 'x',
        8 => 'c',
        9 => 'v',
        11 => 'b',
        12 => 'q',
        13 => 'w',
        14 => 'e',
        15 => 'r',
        16 => 'y',
        17 => 't',
        31 => 'o',
        32 => 'u',
        34 => 'i',
        35 => 'p',
        37 => 'l',
        38 => 'j',
        40 => 'k',
        45 => 'n',
        46 => 'm',
        41 => ';',
        43 => ',',
        44 => '/',
        47 => '.',
        39 => '\'',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::character;

    #[test]
    fn physical_keys_are_unique_and_exclude_commands() {
        let keys: Vec<char> = (0..128).filter_map(character).collect();
        let unique: std::collections::HashSet<_> = keys.iter().collect();
        assert_eq!(keys.len(), 31);
        assert_eq!(keys.len(), unique.len());
        for code in [36, 48, 49, 51, 53, 117, 123, 124, 125, 126] {
            assert_eq!(character(code), None);
        }
    }
}
