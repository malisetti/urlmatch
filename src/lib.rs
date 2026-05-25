#![forbid(unsafe_code)]

use anyhow::{Context, Result};
use regex::Regex;
use url::Url;

pub fn matches_url(
    url_str: &str,
    pattern: &str,
    scheme_filter: Option<&[String]>,
    host_only: bool,
) -> Result<bool> {
    let trimmed = url_str.trim();
    let url = Url::parse(trimmed).with_context(|| format!("invalid URL: {trimmed}"))?;

    if let Some(schemes) = scheme_filter {
        let scheme = url.scheme();
        if !schemes.iter().any(|s| s == scheme) {
            return Ok(false);
        }
    }

    let haystack = if host_only {
        url.host_str().unwrap_or("").to_string()
    } else {
        trimmed.to_string()
    };

    let re = compile_pattern(pattern)?;
    Ok(re.is_match(&haystack))
}

fn compile_pattern(pattern: &str) -> Result<Regex> {
    if is_glob_pattern(pattern) {
        let regex_str = glob_to_regex(pattern);
        Regex::new(&regex_str).context("invalid glob pattern")
    } else {
        Regex::new(pattern).context("invalid regex pattern")
    }
}

fn is_glob_pattern(pattern: &str) -> bool {
    let has_glob = pattern.contains('*') || pattern.contains('?');
    if !has_glob {
        return false;
    }
    let regex_indicators = ['(', '[', '^', '$', '+', '{', '|', '\\'];
    !pattern.chars().any(|c| regex_indicators.contains(&c))
}

fn glob_to_regex(glob: &str) -> String {
    let mut out = String::from("^");
    for ch in glob.chars() {
        match ch {
            '*' => out.push_str(".*"),
            '?' => out.push('.'),
            '.' | '+' | '^' | '$' | '|' | '(' | ')' | '[' | ']' | '{' | '}' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out.push('$');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_matches_full_url() {
        assert!(matches_url(
            "https://github.com/user/repo",
            r"github\.com",
            None,
            false
        )
        .unwrap());
        assert!(!matches_url(
            "https://gitlab.com/user/repo",
            r"github\.com",
            None,
            false
        )
        .unwrap());
    }

    #[test]
    fn host_only_matches_host() {
        assert!(matches_url(
            "https://github.com/path",
            r"github\.com",
            None,
            true
        )
        .unwrap());
    }

    #[test]
    fn scheme_filter() {
        assert!(matches_url(
            "https://github.com/",
            "github",
            Some(&["https".to_string()]),
            true
        )
        .unwrap());
        assert!(!matches_url(
            "ftp://github.com/",
            "github",
            Some(&["https".to_string()]),
            true
        )
        .unwrap());
    }

    #[test]
    fn glob_pattern() {
        assert!(matches_url("https://api.github.com/x", "*.github.com", None, true).unwrap());
    }
}
