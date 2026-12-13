use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

const USAGE: &str = "\
Usage: cargo new-day <year> <day>

Creates a new Advent of Code day crate from `template/` on a new `jj` change off `trunk`.";

#[derive(Debug, PartialEq, Eq)]
struct NewDayArgs {
    year: u16,
    day: u8,
}

impl NewDayArgs {
    fn rel_dir(&self) -> String {
        format!("{}/{:02}", self.year, self.day)
    }

    fn crate_name(&self) -> String {
        format!("y{}d{:02}", self.year, self.day)
    }

    fn commit_message(&self) -> String {
        format!("{} day {}.", self.year, self.day)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    NewDay(NewDayArgs),
    Help,
}

fn parse_args<I, S>(args: I) -> Result<Action, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|s| s.as_ref().to_owned()).collect();
    let str_args: Vec<&str> = args.iter().map(String::as_str).collect();

    match str_args.as_slice() {
        ["-h" | "--help"] | ["new-day", "-h" | "--help"] => Ok(Action::Help),
        ["new-day", year_str, day_str] => {
            let year: u16 = year_str
                .parse()
                .map_err(|_| format!("Invalid year `{year_str}`.\n\n{USAGE}"))?;
            if year < 2015 {
                return Err(format!(
                    "Invalid year `{year}` (expected 2015 or later).\n\n{USAGE}"
                ));
            }

            let day: u8 = day_str
                .parse()
                .map_err(|_| format!("Invalid day `{day_str}`.\n\n{USAGE}"))?;
            if !(1..=25).contains(&day) {
                return Err(format!("Invalid day `{day}` (expected 1..=25).\n\n{USAGE}"));
            }

            Ok(Action::NewDay(NewDayArgs { year, day }))
        }
        _ => Err(USAGE.to_owned()),
    }
}

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask crate must live directly under the workspace root")
}

fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn run_command(cmd: &mut Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|err| format!("Failed to run `{label}`: {err}"))?;
    if !status.success() {
        return Err(format!("`{label}` failed with {status}."));
    }
    Ok(())
}

fn new_day(root: &Path, args: &NewDayArgs) -> Result<(), String> {
    let rel_dir = args.rel_dir();
    let dir = root.join(&rel_dir);
    let name = args.crate_name();
    let message = args.commit_message();
    let template = root.join("template");

    if dir.exists() {
        return Err(format!("Path {rel_dir} already exists."));
    }

    run_command(
        Command::new("jj")
            .args(["new", "-m", &message, "trunk"])
            .current_dir(root),
        "jj new",
    )?;

    if dir.exists() {
        return Err(format!("Path {rel_dir} already exists on trunk."));
    }

    if !template.is_dir() {
        return Err(format!(
            "Template directory not found at {}.",
            template.display()
        ));
    }

    copy_dir_all(&template, &dir)
        .map_err(|err| format!("Failed to copy template to {rel_dir}: {err}"))?;

    let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    run_command(
        Command::new(cargo)
            .args(["init", "--vcs", "none", "--name", &name, &rel_dir])
            .current_dir(root),
        "cargo init",
    )?;

    Ok(())
}

fn main() -> ExitCode {
    match parse_args(env::args().skip(1)) {
        Ok(Action::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Action::NewDay(args)) => match new_day(workspace_root(), &args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("{err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path =
                env::temp_dir().join(format!("aoc-xtask-{label}-{}-{unique}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn parses_valid_year_and_day() {
        assert_eq!(
            parse_args(["new-day", "2026", "1"]),
            Ok(Action::NewDay(NewDayArgs { year: 2026, day: 1 }))
        );
        assert_eq!(
            parse_args(["new-day", "2025", "08"]),
            Ok(Action::NewDay(NewDayArgs { year: 2025, day: 8 }))
        );
        assert_eq!(
            parse_args(["new-day", "2023", "25"]),
            Ok(Action::NewDay(NewDayArgs {
                year: 2023,
                day: 25
            }))
        );
    }

    #[test]
    fn parses_help_flags() {
        assert_eq!(parse_args(["--help"]), Ok(Action::Help));
        assert_eq!(parse_args(["-h"]), Ok(Action::Help));
        assert_eq!(parse_args(["new-day", "--help"]), Ok(Action::Help));
        assert_eq!(parse_args(["new-day", "-h"]), Ok(Action::Help));
    }

    #[test]
    fn rejects_invalid_arguments() {
        assert!(parse_args(["new-day"]).is_err());
        assert!(parse_args(["new-day", "2026"]).is_err());
        assert!(parse_args(["new-day", "2026", "1", "extra"]).is_err());
        assert!(parse_args(["new-day", "1", "2026"]).is_err());
        assert!(parse_args(["new-day", "2026", "0"]).is_err());
        assert!(parse_args(["new-day", "2026", "26"]).is_err());
        assert!(parse_args(["new-day", "abc", "1"]).is_err());
        assert!(parse_args(["other", "2026", "1"]).is_err());
    }

    #[test]
    fn formats_paths_names_and_messages() {
        let args = NewDayArgs { year: 2026, day: 3 };
        assert_eq!(args.rel_dir(), "2026/03");
        assert_eq!(args.crate_name(), "y2026d03");
        assert_eq!(args.commit_message(), "2026 day 3.");

        let args = NewDayArgs {
            year: 2023,
            day: 13,
        };
        assert_eq!(args.rel_dir(), "2023/13");
        assert_eq!(args.crate_name(), "y2023d13");
        assert_eq!(args.commit_message(), "2023 day 13.");
    }

    #[test]
    fn copies_template_recursively() {
        let tmp = TempDir::new("copy");
        let dst = tmp.0.join("2026/01");
        copy_dir_all(&workspace_root().join("template"), &dst).unwrap();

        assert!(dst.join("src/main.rs").is_file());
        assert!(dst.join("src/part1/mod.rs").is_file());
        assert!(dst.join("src/part2/mod.rs").is_file());
        assert!(dst.join("data/input").is_file());
        assert!(dst.join("data/example1").is_file());
    }

    #[test]
    fn cargo_init_initializes_copied_template_without_git() {
        let tmp = TempDir::new("init");
        fs::write(
            tmp.0.join("Cargo.toml"),
            "[workspace]\nresolver = \"3\"\nmembers = []\n",
        )
        .unwrap();

        let rel_dir = "2026/01";
        let dst = tmp.0.join(rel_dir);
        copy_dir_all(&workspace_root().join("template"), &dst).unwrap();

        let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
        run_command(
            Command::new(cargo)
                .args(["init", "--vcs", "none", "--name", "y2026d01", rel_dir])
                .current_dir(&tmp.0),
            "cargo init",
        )
        .unwrap();

        let crate_toml = fs::read_to_string(dst.join("Cargo.toml")).unwrap();
        assert!(crate_toml.contains("name = \"y2026d01\""));
        assert!(!dst.join(".git").exists());
        assert!(!dst.join(".gitignore").exists());
    }
}
