mod helper;

use dotbackup::{cli::Config, error};
use helper::*;
use serial_test::serial;
use std::{env, fs, path::Path};

macro_rules! load_config {
	($path:literal) => {
		Config::try_from(include_str!(concat!("configs/", $path, ".yml"))).unwrap()
	};
}

#[test]
fn test_empty() {
	let config = Config::try_from("");
	assert!(config.is_err());
}

#[test]
fn test_minimal() {
	let config = Config::try_from("backup_dir: ~/backup");
	assert!(config.is_ok());
}

#[test]
#[serial]
fn test_basic() {
	let config = load_config!("basic");

	cleanup();
	write_file("test/.config/app_a/a1.txt", "a1");
	write_file("test/.config/app_a/a2.txt", "a2");
	write_file("test/.config/app_b/b1.txt", "b1");
	write_file("test/.config/app_b/b2.txt", "b2");
	write_file("test/.config/app_b/b3.txt", "b3");
	config.backup().unwrap();
	assert_eq!(
		"a1",
		fs::read_to_string("test/backup/.config/app_a/a1.txt").unwrap()
	);
	assert_eq!(
		"a2",
		fs::read_to_string("test/backup/.config/app_a/a2.txt").unwrap()
	);
	assert_eq!(
		"b1",
		fs::read_to_string("test/backup/.config/app_b/b1.txt").unwrap()
	);
	assert_eq!(
		"b2",
		fs::read_to_string("test/backup/.config/app_b/b2.txt").unwrap()
	);
	assert!(!Path::new("test/backup/.config/app_b/b3.txt").is_file());

	fs::remove_dir_all("test/.config").unwrap();
	write_file("test/backup/.config/app_b/b3.txt", "b3");
	config.setup().unwrap();
	assert_eq!(
		"a1",
		fs::read_to_string("test/.config/app_a/a1.txt").unwrap()
	);
	assert_eq!(
		"a2",
		fs::read_to_string("test/.config/app_a/a2.txt").unwrap()
	);
	assert_eq!(
		"b1",
		fs::read_to_string("test/.config/app_b/b1.txt").unwrap()
	);
	assert_eq!(
		"b2",
		fs::read_to_string("test/.config/app_b/b2.txt").unwrap()
	);
	assert!(!Path::new("test/.config/app_b/b3.txt").is_file());
}

#[test]
fn test_complex_script() {
	let config = load_config!("complex_script");
	assert!(config.backup().is_ok());
}

#[test]
#[serial]
fn test_ignore() {
	let config = load_config!("ignore");

	cleanup();
	write_file("test/.config/app/ignore/global_ignore", "global_ignore");
	write_file("test/.config/app/ignore/app_ignore", "app_ignore");
	write_file("test/.config/app/global_ignore", "global_ignore");
	write_file("test/.config/app/app_ignore", "app_ignore");
	config.backup().unwrap();
	assert!(!Path::new("test/backup/.config/app/ignore/global_ignore").is_file());
	assert!(!Path::new("test/backup/.config/app/ignore/app_ignore").is_file());
	assert!(Path::new("test/backup/.config/app/ignore").is_dir());
	assert_eq!(
		fs::read_to_string("test/backup/.config/app/global_ignore").unwrap(),
		"global_ignore"
	);
	assert_eq!(
		fs::read_to_string("test/backup/.config/app/app_ignore").unwrap(),
		"app_ignore"
	);

	fs::remove_dir_all("test/.config").unwrap();
	write_file(
		"test/backup/.config/app/ignore/global_ignore",
		"global_ignore",
	);
	write_file("test/backup/.config/app/ignore/app_ignore", "app_ignore");
	config.setup().unwrap();
	assert!(!Path::new("test/.config/app/ignore/global_ignore").is_file());
	assert!(!Path::new("test/.config/app/ignore/app_ignore").is_file());
	assert!(Path::new("test/.config/app/ignore").is_dir());
	assert_eq!(
		fs::read_to_string("test/.config/app/global_ignore").unwrap(),
		"global_ignore"
	);
	assert_eq!(
		fs::read_to_string("test/.config/app/app_ignore").unwrap(),
		"app_ignore"
	);
}

#[test]
fn test_unknown_option() {
	let config_a = load_config!("unknown_option");
	let config_b = Config::try_from("backup_dir: test").unwrap();
	assert_eq!(config_a, config_b);
}

#[test]
#[serial]
fn test_os_files() {
	let config = load_config!("os_files");

	cleanup();
	write_file("test/.config/app/all.txt", "all");
	write_file("test/.config/app/linux.txt", "linux");
	write_file("test/.config/app/macos.txt", "macos");
	write_file("test/.config/app/windows.txt", "windows");
	config.backup().unwrap();
	assert_eq!(
		fs::read_to_string("test/backup/.config/app/all.txt").unwrap(),
		"all"
	);
	if cfg!(target_os = "linux") {
		assert_eq!(
			fs::read_to_string("test/backup/.config/app/linux.txt").unwrap(),
			"linux"
		);
	} else {
		assert!(!Path::new("test/backup/.config/app/linux.txt").is_file());
	}
	if cfg!(target_os = "macos") {
		assert_eq!(
			fs::read_to_string("test/backup/.config/app/macos.txt").unwrap(),
			"macos"
		);
	} else {
		assert!(!Path::new("test/backup/.config/app/macos.txt").is_file());
	}
	if cfg!(target_os = "windows") {
		assert_eq!(
			fs::read_to_string("test/backup/.config/app/windows.txt").unwrap(),
			"windows"
		);
	} else {
		assert!(!Path::new("test/backup/.config/app/windows.txt").is_file());
	}

	fs::remove_dir_all("test/.config").unwrap();
	write_file("test/.config/backup/app/linux.txt", "linux");
	write_file("test/.config/backup/app/macos.txt", "macos");
	write_file("test/.config/backup/app/windows.txt", "windows");
	config.setup().unwrap();
	assert_eq!(
		fs::read_to_string("test/.config/app/all.txt").unwrap(),
		"all"
	);
	if cfg!(target_os = "linux") {
		assert_eq!(
			fs::read_to_string("test/.config/app/linux.txt").unwrap(),
			"linux"
		);
	} else {
		assert!(!Path::new("test/.config/app/linux.txt").is_file());
	}
	if cfg!(target_os = "macos") {
		assert_eq!(
			fs::read_to_string("test/.config/app/macos.txt").unwrap(),
			"macos"
		);
	} else {
		assert!(!Path::new("test/.config/app/macos.txt").is_file());
	}
	if cfg!(target_os = "windows") {
		assert_eq!(
			fs::read_to_string("test/.config/app/windows.txt").unwrap(),
			"windows"
		);
	} else {
		assert!(!Path::new("test/.config/app/windows.txt").is_file());
	}
}

#[test]
#[serial]
fn test_global_backup_dir() {
	let config = load_config!("global_backup_dir");

	cleanup();
	write_file("test/.config/app.txt", "app");
	config.backup().unwrap();
	let path = format!(
		"test/backup{}/.config/app.txt",
		if cfg!(target_os = "linux") {
			"_linux"
		} else if cfg!(target_os = "macos") {
			"_macos"
		} else if cfg!(target_os = "windows") {
			"_windows"
		} else {
			""
		}
	);
	assert_eq!(fs::read_to_string(path).unwrap(), "app");

	fs::remove_dir_all("test/.config").unwrap();
	config.setup().unwrap();
	assert_eq!(fs::read_to_string("test/.config/app.txt").unwrap(), "app");
}

#[test]
#[serial]
fn test_app_backup_dir() {
	let config = load_config!("app_backup_dir");

	cleanup();
	write_file("test/.config/app_a.txt", "a");
	write_file("test/.config/app_b.txt", "b");
	config.backup().unwrap();
	assert_eq!(
		fs::read_to_string("test/backup_a/.config/app_a.txt").unwrap(),
		"a"
	);
	let path = format!(
		"test/backup{}/.config/app_b.txt",
		if cfg!(target_os = "linux") {
			"_linux"
		} else if cfg!(target_os = "macos") {
			"_macos"
		} else if cfg!(target_os = "windows") {
			"_windows"
		} else {
			""
		}
	);
	assert_eq!(fs::read_to_string(path).unwrap(), "b");

	fs::remove_dir_all("test/.config").unwrap();
	config.setup().unwrap();
	assert_eq!(fs::read_to_string("test/.config/app_a.txt").unwrap(), "a");
	assert_eq!(fs::read_to_string("test/.config/app_b.txt").unwrap(), "b");
}

// Disable this on Windows, because setting home directory on Windows needs
// changing the user's profile
#[test]
#[serial]
#[cfg(not(target_os = "windows"))]
fn test_expandhome() {
	let home = env::current_dir().unwrap().join("test");
	set_home(&home);

	let config = load_config!("expandhome");
	assert_eq!(config.get_dotfile_root(), home);

	cleanup();
	write_file("test/.config/app.txt", "app");
	config.backup().unwrap();
	assert_eq!(
		fs::read_to_string("test/backup/.config/app.txt").unwrap(),
		"app"
	);

	fs::remove_dir_all("test/.config").unwrap();
	config.setup().unwrap();
	assert_eq!(fs::read_to_string("test/.config/app.txt").unwrap(), "app");
}

#[test]
#[serial]
fn test_fail_exit() {
	let config = load_config!("fail_exit");

	cleanup();
	write_file("test/.config/app.txt", "app");
	assert!(
		config
			.backup()
			.is_err_and(|e| e.r#type == error::Type::System)
	);
	assert!(!Path::new("test/backup/.config/app.txt").is_file());
}

#[test]
fn test_shells() {
	let shells = if cfg!(target_os = "windows") {
		// not testing bash for Windows because it is likely to be installed by WSL
		vec!["sh", "cmd", "pwsh"]
	} else {
		vec!["sh", "bash"]
	};
	for shell in shells {
		let config = Config::try_from(
			format!("backup_dir: test/backup\nshell: {shell}\npre_backup: ['echo hello']").as_str(),
		)
		.unwrap();
		assert!(config.backup().is_ok());
	}
}

#[test]
#[serial]
fn test_backup_dir_env() {
	cleanup();
	fs::create_dir_all("test/backup").unwrap();

	let shells = if cfg!(target_os = "windows") {
		vec!["sh", "cmd", "pwsh"]
	} else {
		vec!["sh", "bash"]
	};
	let mut config = load_config!("backup_dir_env");
	config.selected_apps = shells.iter().map(|s| s.to_string()).collect();
	assert!(config.backup().is_ok());

	for shell in shells {
		assert_eq!(
			fs::read_to_string(format!("test/backup/{shell}"))
				.unwrap()
				.trim(),
			shell
		);
	}
}
