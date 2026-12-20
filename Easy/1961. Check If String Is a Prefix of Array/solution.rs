impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        if s.len() < words[0].len() {
            return false;
        }
        let mut i = 0;
        let (mut l, mut r) = (0, words[i].len());
        let mut slice = &s[l..r];
        while slice == words[i] && i < words.len() {
            if r == s.len() {
                return true;
            }
            if i + 1 >= words.len() || r + words[i + 1].len() > s.len() {
                break;
            }
            i += 1;
            l = r;
            r += words[i].len();
            slice = &s[l..r];
        }
        false
    }
}
