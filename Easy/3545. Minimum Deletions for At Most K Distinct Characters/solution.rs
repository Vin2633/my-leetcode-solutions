use std::collections::HashMap;

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut seen: HashMap<char, i32> = HashMap::new();

        for c in s.chars() {
            let x = seen.entry(c).or_insert(0);
            *x += 1;
        }

        let mut counts: Vec<_> = seen.iter().collect();
        &counts.sort_by(|a, b| a.1.cmp(b.1));

        let mut res = 0;

        let d = counts.len() - k as usize;
        if d as i32 <= 0 {
            return 0;
        }

        for i in 0..d {
            res += counts[i].1;
        }
        res
    }
}
