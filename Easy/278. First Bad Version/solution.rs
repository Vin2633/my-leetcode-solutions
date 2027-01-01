// The API isBadVersion is defined for you.
// isBadVersion(version:i32)-> bool;
// to call it use self.isBadVersion(version)

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let mut l = 1;
        let mut r = n;
        let mut res = 0;

        while l <= r {
            let mid = l + (r - l) / 2;
            if self.isBadVersion(mid) {
                res = mid;
                r = mid - 1;
            } else {
                l = mid + 1;
            }
        }
        res
    }
}
