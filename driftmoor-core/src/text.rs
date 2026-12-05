//! Small text helpers shared by the interface.

/// A number with comma thousands separators: 1234567 -> "1,234,567".
pub fn commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A coin amount kept short for labels: 950, 9,500, 95k, 9.5M.
pub fn short_gp(n: u64) -> String {
    if n < 10_000 {
        commas(n)
    } else if n < 10_000_000 {
        format!("{}k", n / 1_000)
    } else {
        format!("{}M", n / 1_000_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_gp_shortens_big_amounts() {
        assert_eq!(short_gp(950), "950");
        assert_eq!(short_gp(9_500), "9,500");
        assert_eq!(short_gp(95_400), "95k");
        assert_eq!(short_gp(12_000_000), "12M");
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(commas(0), "0");
        assert_eq!(commas(999), "999");
        assert_eq!(commas(1000), "1,000");
        assert_eq!(commas(13_034_431), "13,034,431");
        assert_eq!(commas(200_000_000), "200,000,000");
    }
}
