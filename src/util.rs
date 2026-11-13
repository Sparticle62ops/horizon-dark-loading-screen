//! 1:1 of Util.java.

pub fn pad_start(s: &str, min_length: usize, padding: char) -> String {
    let len = s.chars().count();
    if len < min_length {
        // java: StringBuilder(minLength) padded with `padding` until the
        // padding length is reached, then `s` appended.
        let mut result = String::new();
        let padding_length = min_length - len;
        while result.chars().count() < padding_length {
            result.push(padding);
        }
        result.push_str(s);
        result
    } else {
        s.to_string()
    }
}
