use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::config::{ErrorPolicy, JobConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
	Idle,
	Running,
	Paused,
	Failing,
	Stopped,
}

impl std::fmt::Display for JobState {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			JobState::Idle => write!(f, "idle"),
			JobState::Running => write!(f, "running"),
			JobState::Paused => write!(f, "paused"),
			JobState::Failing => write!(f, "failing"),
			JobState::Stopped => write!(f, "stopped"),
		}
	}
}

#[derive(Debug, Clone)]
pub struct JobRuntime {
	pub config: JobConfig,
	pub state: JobState,
	pub last_run: Option<DateTime<Local>>,
	pub last_exit: Option<i32>,
	pub next_run: Option<DateTime<Local>>,
	pub consecutive_failures: u32,
	pub backoff_until: Option<DateTime<Local>>,
}

impl JobRuntime {
	pub fn new(config: JobConfig) -> Self {
		Self {
			config,
			state: JobState::Idle,
			last_run: None,
			last_exit: None,
			next_run: None,
			consecutive_failures: 0,
			backoff_until: None,
		}
	}

	pub fn record_success(&mut self) {
		self.last_exit = Some(0);
		self.last_run = Some(Local::now());
		self.consecutive_failures = 0;
		self.backoff_until = None;
		self.state = JobState::Idle;
	}

	pub fn record_failure(&mut self, exit_code: i32) {
		self.last_exit = Some(exit_code);
		self.last_run = Some(Local::now());
		self.consecutive_failures += 1;

		match self.config.on_error {
			ErrorPolicy::Continue => {
				self.state = JobState::Idle;
			}
			ErrorPolicy::Backoff => {
				let delay_secs = 2u64.pow(self.consecutive_failures.min(10));
				let delay = chrono::Duration::seconds(delay_secs as i64);
				self.backoff_until = Some(Local::now() + delay);
				self.state = JobState::Failing;
			}
			ErrorPolicy::Stop => {
				if self.consecutive_failures >= 3 {
					self.state = JobState::Stopped;
					tracing::warn!(
						job = %self.config.name,
						failures = self.consecutive_failures,
						"job stopped after repeated failures"
					);
				} else {
					self.state = JobState::Failing;
				}
			}
		}
	}
}

pub type SchedulerState = Arc<RwLock<HashMap<String, JobRuntime>>>;

pub fn new_state() -> SchedulerState {
	Arc::new(RwLock::new(HashMap::new()))
}
