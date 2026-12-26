use std::collections::HashSet;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut set: HashSet<i32> = HashSet::new();
        for b in bulbs {
            if !set.contains(&b) {
                set.insert(b);
            } else {
                set.remove(&b);
            }
        }
        let mut res = Vec::from_iter(set);
        res.sort();
        res
    }
}
