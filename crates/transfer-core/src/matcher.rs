//! Case-insensitive wildcard matching for table include/exclude filters.

/// `*` = any sequence, `?` = exactly one char. Plain patterns match exactly.
fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn matches_pattern(name: &str, patterns: &[String]) -> bool {
    let name = name.to_lowercase();
    for pattern in patterns {
        let pattern = pattern.trim().to_lowercase();
        if pattern.is_empty() {
            continue;
        }
        if pattern.contains('*') || pattern.contains('?') {
            if wildcard_match(&pattern, &name) {
                return true;
            }
        } else if pattern == name {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pats(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn exact_case_insensitive() {
        assert!(matches_pattern("Users", &pats(&["users"])));
        assert!(!matches_pattern("users_log", &pats(&["users"])));
    }

    #[test]
    fn star_prefix_and_suffix() {
        assert!(matches_pattern("django_session", &pats(&["django_*"])));
        assert!(matches_pattern("audit_log", &pats(&["*_log"])));
        assert!(!matches_pattern("logs", &pats(&["*_log"])));
    }

    #[test]
    fn question_mark_single_char() {
        assert!(matches_pattern("t1", &pats(&["t?"])));
        assert!(!matches_pattern("t12", &pats(&["t?"])));
    }

    #[test]
    fn blank_patterns_skipped_and_empty_list_false() {
        assert!(!matches_pattern("x", &pats(&["", "  "])));
        assert!(!matches_pattern("x", &pats(&[])));
    }
}
