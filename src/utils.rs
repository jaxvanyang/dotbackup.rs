#[macro_use]
pub mod log;
pub mod expandhome;

pub use expandhome::*;

use crate::{cli::config::Shell, error::Result, sys_error};
use glob::Pattern;
use std::{
	fs,
	io::{self, Write},
	path::{Path, PathBuf},
	process::{Command, Stdio},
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
				"Trying to run {shell} script on Windows system, you may want to change the `shell` option in configuration"
			);
		}
	} else if matches!(shell, Shell::Cmd | Shell::Pwsh) {
		warn!(
			"Trying to run {shell} script on non-Windows system, you may want to change the `shell` option in configuration"
		);
	}

	let mut command = hook_command(shell, script);

	command.env("BACKUP_DIR", backup_dir);
	if shell != Shell::Cmd {
		command.stdin(Stdio::piped());
	}
	let mut process = command
		.spawn()
		.map_err(|e| sys_error!("failed to spawn {shell}: {e}"))?;

	if shell != Shell::Cmd {
		let script = match shell {
			Shell::Sh | Shell::Bash => format!("set -ex\n{script}"),
			Shell::Pwsh => format!("$ErrorActionPreference = 'Stop'\n{script}"),
			Shell::Cmd => unreachable!(),
		};
		process
			.stdin
			.take()
			.ok_or(sys_error!("failed to open stdin of {shell}"))?
			.write_all(script.as_bytes())
			.map_err(|e| sys_error!("failed to write stdin of {shell}: {e}"))?;
	}

	let status = process.wait().map_err(|e| sys_error!("{e}"))?;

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
			command.arg("-s");
		}
		Shell::Cmd => {
			command.args(["/D", "/C"]).arg(script);
		}
		Shell::Pwsh => {
			command.args(["-NoProfile", "-NonInteractive", "-Command", "-"]);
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
			error!("Failed to run the script using {shell}:\n{hook}");
			return result;
		}
	}

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{Shell, hook_command};

	#[test]
	fn test_hook_commands_for_all_shells() {
		let cases = [
			(Shell::Sh, "sh", vec!["-s"]),
			(Shell::Bash, "bash", vec!["-s"]),
			(Shell::Cmd, "cmd", vec!["/D", "/C", "echo test"]),
			(
				Shell::Pwsh,
				"pwsh",
				vec!["-NoProfile", "-NonInteractive", "-Command", "-"],
			),
		];

		for (shell, program, expected_args) in cases {
			let script = if shell == Shell::Cmd {
				"echo test"
			} else {
				"ignored"
			};
			let command = hook_command(shell, script);
			assert_eq!(command.get_program(), program);
			assert_eq!(
				command
					.get_args()
					.map(|arg| arg.to_str().unwrap())
					.collect::<Vec<_>>(),
				expected_args
			);
		}
	}
}
