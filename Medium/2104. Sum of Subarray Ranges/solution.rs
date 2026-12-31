impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut ans: i64 = 0;
        let mut stack = vec![];

        // Find sum of all minimum
        for right in 0..=n {
            while !stack.is_empty() && (right == n || nums[right] < nums[stack[stack.len() - 1]]) {
                let mid = stack.pop().unwrap();
                let left = match stack.is_empty() {
                    true => -1,
                    _ => stack[stack.len() - 1] as i64,
                };
                ans -= nums[mid] as i64 * (right - mid) as i64 * (mid as i64 - left);
            }
            stack.push(right);
        }

        stack.pop();
        // Find sum of all maximum
        for right in 0..=n {
            while !stack.is_empty() && (right == n || nums[right] > nums[stack[stack.len() - 1]]) {
                let mid = stack.pop().unwrap();
                let left = match stack.is_empty() {
                    true => -1,
                    _ => stack[stack.len() - 1] as i64,
                };
                ans += nums[mid] as i64 * (right - mid) as i64 * (mid as i64 - left);
            }
            stack.push(right);
        }
        ans
    }
}
