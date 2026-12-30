use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut distinct = HashMap::new();

        for s in &arr {
            distinct
                .entry(s)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }

        let mut seen = 0;
        for s in &arr {
            if *distinct.get(&s).unwrap() == 1 {
                seen += 1;
                if seen == k {
                    return s.to_string();
                }
            }
        }

        String::from("")
    }
}
