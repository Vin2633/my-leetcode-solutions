impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut digits = vec![0; 9];
        let mut max: i32 = -1;
        let mut ans: i32 = -1;

        for c in s.bytes() {
            if c - b'0' > 9 {
                continue;
            } else {
                let val = (c - b'0') as i32;
                if val > max {
                    ans = max;
                    max = val;
                }
                if val < max && val > ans {
                    ans = val;
                }
            }
        }

        if ans == max {
            -1
        } else {
            ans
        }
    }
}
