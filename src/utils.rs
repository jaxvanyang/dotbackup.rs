#[macro_use]
pub mod log;
pub mod expandhome;

pub use expandhome::*;

use crate::{cli::config::Shell, error::Result, sys_error};
use glob::Pattern;
use std::{
	fs, io,
	path::{Path, PathBuf},
	process::Command,
};

#[allow(clippy::missing_panics_doc)]
pub fn copy_dir_all(
	from: impl AsRef<Path>,
	to: impl AsRef<Path>,
	ignore: &Vec<Pattern>,
	verbose: bool,
) -> io::Result<()> {
	fs::create_dir_all(&to)?;

	for entry in from.as_ref().read_dir()? {
		let entry = entry?;
		let path = entry.path();
		let mut is_ignored = false;

		for pattern in ignore {
			if pattern.matches_path(&PathBuf::from(path.file_name().unwrap())) {
				log!(verbose, "ignore {}", path.display());
				is_ignored = true;
				break;
			}
		}

		if is_ignored {
			continue;
		}

		if entry.file_type()?.is_dir() {
			copy_dir_all(
				entry.path(),
				to.as_ref().join(entry.file_name()),
				ignore,
				verbose,
			)?;
		} else {
			let from = entry.path();
			let to = to.as_ref().join(entry.file_name());
			log!(verbose, "copy {} -> {}", from.display(), to.display());
			fs::copy(from, to)?;
		}
	}
	Ok(())
}

pub fn run_hook(script: &str, backup_dir: &Path, shell: Shell) -> Result<()> {
	if cfg!(target_os = "windows") {
		if matches!(shell, Shell::Sh | Shell::Bash) {
			warn!(
				"Trying to run {} script on Windows system, you may want to change the `shell` option in configuration",
				shell.name()
			);
		}
	} else if matches!(shell, Shell::Cmd | Shell::Pwsh) {
		warn!(
			"Trying to run {} script on non-Windows system, you may want to change the `shell` option in configuration",
			shell.name()
		);
	}

	let status = hook_command(shell, script)
		.env("BACKUP_DIR", backup_dir)
		.spawn()
		.map_err(|e| sys_error!("failed to spawn {shell}: {e}"))?
		.wait()
		.map_err(|e| sys_error!("failed to wait for {shell}: {e}"))?;

	if status.success() {
		Ok(())
	} else {
		Err(sys_error!(
			"{shell} returned non-zero: {}",
			status.code().unwrap_or(-1)
		))
	}
}

fn hook_command(shell: Shell, script: &str) -> Command {
	let mut command = Command::new(shell.to_string());
	match shell {
		Shell::Sh | Shell::Bash => {
			command.args(["-c", format!("set -ex\n{script}").as_str()]);
		}
		Shell::Cmd => {
			command.args(["/D", "/C", script]);
		}
		Shell::Pwsh => {
			command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
		}
	}

	command
}

pub fn run_hooks(hooks: &[String], backup_dir: &Path, name: &str, shell: Shell) -> Result<()> {
	let n = hooks.len();
	for (i, hook) in hooks.iter().enumerate() {
		info!("Running {name} [{}/{n}]", i + 1);
		let result = run_hook(hook, backup_dir, shell);
		if result.is_err() {
			error!("Failed to run the script using {}:\n{hook}", shell.name());
			return result;
		}
	}

	Ok(())
}
