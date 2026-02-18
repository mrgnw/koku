use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
	#[serde(rename = "job")]
	pub jobs: Vec<JobConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobConfig {
	pub name: String,
	pub cron: String,
	pub command: String,
	#[serde(default)]
	pub dir: Option<String>,
	#[serde(default)]
	pub on_error: ErrorPolicy,
	#[serde(default)]
	pub overlap: bool,
	#[serde(default)]
	pub timeout: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ErrorPolicy {
	#[default]
	Continue,
	Backoff,
	Stop,
}

impl Config {
	pub fn load(path: &PathBuf) -> Result<Self, String> {
		let content = std::fs::read_to_string(path)
			.map_err(|e| format!("failed to read {}: {}", path.display(), e))?;
		toml::from_str(&content)
			.map_err(|e| format!("failed to parse {}: {}", path.display(), e))
	}

	pub fn default_path() -> PathBuf {
		let paths = muzan::DaemonPaths::new("koku");
		paths.config_dir().join("config.toml")
	}

	pub fn validate(&self) -> Vec<String> {
		let mut errors = Vec::new();
		let mut names = std::collections::HashSet::new();

		for job in &self.jobs {
			if job.name.is_empty() {
				errors.push("job has empty name".to_string());
			}
			if !names.insert(&job.name) {
				errors.push(format!("duplicate job name: {}", job.name));
			}
			if let Err(e) = croner::Cron::new(&job.cron).parse() {
				errors.push(format!("job '{}': invalid cron expression '{}': {}", job.name, job.cron, e));
			}
			if job.command.is_empty() {
				errors.push(format!("job '{}': empty command", job.name));
			}
			if let Some(ref timeout) = job.timeout {
				if parse_duration(timeout).is_none() {
					errors.push(format!("job '{}': invalid timeout '{}'", job.name, timeout));
				}
			}
		}

		errors
	}
}

pub fn parse_duration(s: &str) -> Option<std::time::Duration> {
	let s = s.trim();
	if s.is_empty() {
		return None;
	}

	let (num_str, unit) = if s.ends_with("ms") {
		(&s[..s.len() - 2], "ms")
	} else {
		let split = s.len() - 1;
		if split == 0 {
			return None;
		}
		(&s[..split], &s[split..])
	};

	let num: u64 = num_str.trim().parse().ok()?;

	match unit {
		"s" => Some(std::time::Duration::from_secs(num)),
		"m" => Some(std::time::Duration::from_secs(num * 60)),
		"h" => Some(std::time::Duration::from_secs(num * 3600)),
		"ms" => Some(std::time::Duration::from_millis(num)),
		_ => None,
	}
}

pub const INIT_CONFIG: &str = r#"# koku — cron job configuration
# Docs: see `ku check` to validate, `ku status` to view job states

# [[job]]
# name = "backup"
# cron = "0 2 * * *"           # daily at 2am
# command = "bash backup.sh"
# dir = "/home/user/scripts"   # working directory (optional)
# on_error = "backoff"         # continue | backoff | stop (default: continue)
# overlap = false              # allow concurrent runs (default: false)
# timeout = "30m"              # kill after duration (optional): 30s, 5m, 1h

# [[job]]
# name = "cleanup"
# cron = "*/15 * * * *"        # every 15 minutes
# command = "python3 cleanup.py"
"#;
