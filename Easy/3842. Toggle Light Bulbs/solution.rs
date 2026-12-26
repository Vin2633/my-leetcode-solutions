impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on = vec![false; 101];

        for b in bulbs {
            on[b as usize] = !on[b as usize];
        }
        let mut res = vec![];

        for i in 1..101 {
            if on[i] {
                res.push(i as i32);
            }
        }
        res
    }
}

// Alternative O(n log n) due to sort()
// use std::collections::HashSet;

// impl Solution {
//     pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
//         let mut set: HashSet<i32> = HashSet::new();
//         for b in bulbs {
//             if !set.contains(&b) {
//                 set.insert(b);
//             } else {
//                 set.remove(&b);
//             }
//         }
//         let mut res = Vec::from_iter(set);
//         res.sort();
//         res
//     }
// }
