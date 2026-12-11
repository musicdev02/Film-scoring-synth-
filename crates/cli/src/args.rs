//! Tiny argument parser: `--key value`, `--flag`, positionals.

use std::collections::HashMap;

const FLAGS: &[&str] = &[
    "global",
    "layer",
    "all",
    "check",
    "normalize",
    "boost",
    "help",
    "json",
    "list",
    "no-normalize",
    "quiet",
];

#[derive(Default, Debug)]
pub struct Args {
    pub positional: Vec<String>,
    opts: HashMap<String, Vec<String>>,
}

impl Args {
    pub fn parse(items: &[String]) -> Result<Args, String> {
        let mut a = Args::default();
        let mut i = 0;
        while i < items.len() {
            let s = &items[i];
            if let Some(k) = s.strip_prefix("--") {
                if let Some((k, v)) = k.split_once('=') {
                    a.opts.entry(k.to_string()).or_default().push(v.to_string());
                } else if FLAGS.contains(&k) {
                    a.opts.entry(k.to_string()).or_default().push("true".into());
                } else {
                    i += 1;
                    let v = items
                        .get(i)
                        .ok_or_else(|| format!("option --{k} needs a value"))?;
                    a.opts.entry(k.to_string()).or_default().push(v.clone());
                }
            } else {
                a.positional.push(s.clone());
            }
            i += 1;
        }
        Ok(a)
    }
    pub fn get(&self, k: &str) -> Option<&str> {
        self.opts.get(k).and_then(|v| v.last()).map(|s| s.as_str())
    }
    pub fn all(&self, k: &str) -> Vec<&str> {
        self.opts
            .get(k)
            .map(|v| v.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default()
    }
    pub fn flag(&self, k: &str) -> bool {
        self.opts.contains_key(k)
    }
    pub fn num(&self, k: &str, default: f32) -> Result<f32, String> {
        match self.get(k) {
            None => Ok(default),
            Some(v) => v
                .parse::<f32>()
                .map_err(|_| format!("--{k}: '{v}' is not a number")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mixed() {
        let v: Vec<String> = [
            "render",
            "--preset",
            "Dark Fog",
            "--check",
            "--macro=a=1",
            "--macro",
            "b=2",
            "x",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let a = Args::parse(&v).unwrap();
        assert_eq!(a.positional, vec!["render", "x"]);
        assert_eq!(a.get("preset"), Some("Dark Fog"));
        assert!(a.flag("check"));
        assert_eq!(a.all("macro"), vec!["a=1", "b=2"]);
        assert!(Args::parse(&["--out".to_string()]).is_err());
        assert_eq!(a.num("missing", 3.0).unwrap(), 3.0);
    }
}
