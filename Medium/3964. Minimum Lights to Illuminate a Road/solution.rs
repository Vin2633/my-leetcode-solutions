impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0; n + 1];

        for (i, v) in lights.into_iter().enumerate() {
            if v > 0 {
                diff[i.saturating_sub(v as usize)] += 1;
                diff[(i + v as usize + 1).min(n)] -= 1;
            }
        }
        diff[n] += 1;

        let mut lit = 0;
        let mut len = 0;
        let mut res = 0;

        for d in diff {
            lit += d;

            if lit > 0 {
                res += (len + 2) / 3;
                len = 0;
            } else {
                len += 1;
            }
        }

        res
    }
}
