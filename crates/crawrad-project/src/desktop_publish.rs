//! **Publishes a desktop program so that it runs on another computer.**
//!
//! What a build leaves in `target/` runs only where it was built: it reads its fonts from
//! the folders of Cargo. Here it is built to read them beside itself, and put in
//! `<project>/dist/<name>` with them and with the licences of what it is made of. On
//! Windows a setup program is made too, when Inno Setup is on this machine; its script
//! is left there either way.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crawrad_os::process::CargoCall;

use crate::background_card::STOPPED;
use crate::web_run::{Step, check_destination, copy_dir_all, metadata, replace_destination};
use crate::workspace::CargoPackage;

/// The folder beside the program where it finds its fonts, as Makepad is told to look.
const RESOURCES: &str = "resources";
/// The licences of what the program is made of.
const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";
/// This one comes with Makepad in a version that cannot be handed on with a program; the
/// runtime has the same letters in one that can.
const REPLACED_FONT: &str = "LiberationMono-Regular.ttf";

/// A program that was published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    /// The folder that has all it needs.
    pub folder: PathBuf,
    pub setup: Setup,
    /// The databases of the project that went with it, rows and all.
    pub databases: Vec<String>,
}

/// What became of the setup program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Setup {
    Made(PathBuf),
    /// The script is there, and what makes a program of it is not on this machine.
    NoInnoSetup(PathBuf),
    /// Only Windows has one.
    NotHere,
}

impl Published {
    /// What the IDE says when it is done.
    pub fn told(&self) -> String {
        let folder = self.folder.display();
        let told = match &self.setup {
            Setup::Made(setup) => format!("published — {folder}, and {}", setup.display()),
            Setup::NoInnoSetup(script) => format!(
                "published — {folder}. For a setup program, install Inno Setup 6 and publish \
                 again, or compile {}",
                script.display()
            ),
            Setup::NotHere => format!("published — {folder}"),
        };
        match self.databases.join(", ") {
            none if none.is_empty() => told,
            names => format!("{told}. With the rows of {names}"),
        }
    }
}

/// The program as its setup names it.
struct Program<'a> {
    name: &'a str,
    title: &'a str,
    version: &'a str,
    author: &'a str,
    icon: Option<&'a Path>,
    /// Where each database is, below the folder of the program.
    databases: &'a [String],
}

/// Builds `package`, whose folder is `member`, and puts it in `<member>/dist`.
///
/// # Errors
/// In the words of the build when it fails, and when `dist` has files that no publish of
/// ours wrote: nothing of them is touched.
pub fn publish(
    root: &Path,
    member: &Path,
    package: &str,
    watch: &mut dyn FnMut(Step<'_>),
    stopped: &dyn Fn() -> bool,
) -> Result<Published, String> {
    let dist = member.join("dist");
    check_destination(&dist)?;
    let about = metadata(CargoCall::new(["metadata", "--format-version", "1"], root))?;
    let own = about.packages.iter().find(|one| one.name == package);
    let own = own.ok_or_else(|| format!("{package} is not in this workspace"))?;
    let others = companions(&about.packages, own, &about.workspace_root);
    let databases = databases(member)?;
    let title = crate::project_options::read(member).title;
    crate::project_options::refresh_rc(member, &title, &own.version)?;
    build(root, package, &others, watch, stopped)?;

    let what = format!("{package} with its fonts and licences");
    watch(Step::Stage {
        action: "Packaging",
        what: &what,
    });
    let built = |program: &str| {
        let exe = format!("{program}{}", std::env::consts::EXE_SUFFIX);
        about.target_directory.join("release").join(exe)
    };
    if !built(package).is_file() {
        return Err(format!("{package} has no program to publish"));
    }
    let fill = |dist: &Path| {
        let folder = dist.join(package);
        make(&folder)?;
        // Made again whenever it is asked for: it does not go to the repository
        write(&dist.join(".gitignore"), "*\n")?;
        let programs = others.iter().flat_map(|one| one.programs());
        for one in programs.chain([package]).map(built) {
            copy(&one, &folder.join(one.file_name().unwrap_or_default()))?;
        }
        resources(&about.packages, &folder.join(RESOURCES))?;
        write(
            &folder.join(NOTICES),
            &notices(&about.packages, &about.workspace_root),
        )?;
        for one in licences(root).into_iter().chain(licences(member)) {
            copy(&one, &folder.join(one.file_name().unwrap_or_default()))?;
        }

        for name in &databases {
            let to = folder.join(name);
            make(to.parent().unwrap_or(&folder))?;
            copy(&member.join(name), &to)?;
        }

        let icon = member.join("icon.ico");
        let program = Program {
            name: package,
            title: &title,
            version: &own.version,
            author: own.authors.first().map_or("", String::as_str),
            icon: icon.is_file().then_some(&icon),
            databases: &databases,
        };
        let setup = if cfg!(windows) {
            setup(dist, &program, watch, stopped)?
        } else {
            Setup::NotHere
        };
        Ok(setup)
    };
    let setup = replace_destination(&dist, fill)?;
    // The path as the system writes it, whatever way the project was opened
    let dist: PathBuf = dist.components().collect();
    let moved = |made: PathBuf| dist.join(made.file_name().unwrap_or_default());
    let setup = match setup {
        Setup::Made(made) => Setup::Made(moved(made)),
        Setup::NoInnoSetup(script) => Setup::NoInnoSetup(moved(script)),
        Setup::NotHere => Setup::NotHere,
    };
    Ok(Published {
        folder: dist.join(package),
        setup,
        databases,
    })
}

/// The SQLite files of the project that its forms open: they go beside the program, where it
/// looks for them on another computer.
///
/// # Errors
/// When one has rows that are not in the file itself yet, which a copy would lose.
fn databases(member: &Path) -> Result<Vec<String>, String> {
    let names = crate::save_template::database_files(member);
    let pending = |name: &&String| {
        // What is being written, in the two ways SQLite has of doing it
        ["wal", "journal"].iter().any(|log| {
            let log = std::fs::metadata(member.join(format!("{name}-{log}")));
            log.is_ok_and(|log| log.len() > 0)
        })
    };
    match names.iter().find(pending) {
        Some(name) => Err(format!(
            "{name} is open in a program: close it and publish again"
        )),
        None => Ok(names),
    }
}

/// The packages of this workspace that `own` needs and that make a program too: it goes
/// beside this one, which may start it.
fn companions<'a>(
    packages: &'a [CargoPackage],
    own: &CargoPackage,
    root: &Path,
) -> Vec<&'a CargoPackage> {
    let named = |one: &CargoPackage| own.dependencies.iter().any(|need| need.name == one.name);
    let ours = |one: &CargoPackage| one.manifest_path.starts_with(root);
    let makes = |one: &CargoPackage| one.programs().next().is_some();
    let found = packages.iter();
    found
        .filter(|one| named(one) && ours(one) && makes(one))
        .collect()
}

fn build(
    root: &Path,
    package: &str,
    others: &[&CargoPackage],
    watch: &mut dyn FnMut(Step<'_>),
    stopped: &dyn Fn() -> bool,
) -> Result<(), String> {
    let what = format!("{package} for other computers");
    watch(Step::Stage {
        action: "Building",
        what: &what,
    });
    let mut args = vec!["build", "--release", "-p", package];
    args.extend(others.iter().flat_map(|one| ["-p", one.name.as_str()]));
    let mut command = CargoCall::new(args, root).progress_command();
    command.env("MAKEPAD_PACKAGE_DIR", RESOURCES);
    let feed = |pipe, line: &str| watch(Step::Cargo { pipe, line });
    let built = crawrad_os::process::stream(&mut command, feed, stopped)?;
    if stopped() {
        return Err(STOPPED.into());
    }
    match built.success {
        true => Ok(()),
        false => Err(built.report().unwrap_or_else(|| "the build failed".into())),
    }
}

/// Puts in `into` what each package reads while the program runs: `<package>/resources`.
fn resources(packages: &[CargoPackage], into: &Path) -> Result<(), String> {
    let folder = |one: &CargoPackage| Some(one.manifest_path.parent()?.join(RESOURCES));
    for one in packages {
        let Some(from) = folder(one).filter(|from| from.is_dir()) else {
            continue;
        };
        let to = into.join(one.name.replace('-', "_")).join(RESOURCES);
        copy_dir_all(&from, &to).map_err(|e| format!("cannot copy {}: {e}", from.display()))?;
    }
    let runtime = packages
        .iter()
        .find(|one| one.name == "crawrad-runtime-makepad");
    let widgets = into.join("makepad_widgets").join(RESOURCES);
    if let Some(ours) = runtime.and_then(folder)
        && widgets.join(REPLACED_FONT).is_file()
        && ours.join(REPLACED_FONT).is_file()
    {
        copy(&ours.join(REPLACED_FONT), &widgets.join(REPLACED_FONT))?;
    }
    Ok(())
}

/// The files of `folder` that say under what terms it is.
fn licences(folder: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut found: Vec<PathBuf> = files
        .map(|one| one.path())
        .filter(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let name = name.to_ascii_uppercase();
            let words = ["LICENSE", "LICENCE", "COPYING", "NOTICE"];
            path.is_file() && words.iter().any(|word| name.starts_with(word))
        })
        .collect();
    found.sort();
    found
}

/// Every package the program is made of, with its terms as it says them; those of the
/// project itself, in `root`, are not of others. A text that several share is written once.
fn notices(packages: &[CargoPackage], root: &Path) -> String {
    let mut texts: Vec<(String, Vec<String>)> = Vec::new();
    let mut out = String::from("This program is made with these packages:\n\n");
    let others = |one: &&CargoPackage| !one.manifest_path.starts_with(root);
    for one in packages.iter().filter(others) {
        let terms = one.license.as_deref().unwrap_or("its own terms");
        let name = format!("{} {}", one.name, one.version);
        let _ = writeln!(out, "{name}: {terms}");
        for file in one.manifest_path.parent().map(licences).unwrap_or_default() {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let text = text.trim().replace("\r\n", "\n");
            match texts.iter_mut().find(|(known, _)| *known == text) {
                Some((_, who)) if who.contains(&name) => {}
                Some((_, who)) => who.push(name.clone()),
                None => texts.push((text, vec![name.clone()])),
            }
        }
    }
    for (text, who) in texts {
        let _ = write!(out, "\n{}\n{}\n\n{text}\n", "-".repeat(72), who.join(", "));
    }
    out
}

/// Writes the script of the setup beside the folder, and makes the setup when it can.
fn setup(
    dist: &Path,
    program: &Program<'_>,
    watch: &mut dyn FnMut(Step<'_>),
    stopped: &dyn Fn() -> bool,
) -> Result<Setup, String> {
    let dist: PathBuf = dist.components().collect();
    let script = dist.join(format!("{}.iss", program.name));
    // Inno Setup reads a script as UTF-8 only when it begins by saying so
    write(&script, &format!("\u{feff}{}", script_of(program)))?;
    let Some(compiler) = inno_setup() else {
        return Ok(Setup::NoInnoSetup(script));
    };
    let what = format!("the setup of {}", program.name);
    watch(Step::Stage {
        action: "Packaging",
        what: &what,
    });
    let mut command = crawrad_os::process::no_console(&compiler);
    let command = command.arg("/Q").arg(&script);
    let made = crawrad_os::process::stream(command, |_, _| (), stopped)?;
    if stopped() {
        return Err(STOPPED.into());
    }
    if !made.success {
        let why = [made.stdout.trim(), made.stderr.trim()].join("\n");
        return Err(format!(
            "Inno Setup could not make the setup: {}",
            why.trim()
        ));
    }
    Ok(Setup::Made(
        dist.join(format!("{}.exe", setup_name(program))),
    ))
}

fn setup_name(program: &Program<'_>) -> String {
    format!("{}-{}-setup", program.name, program.version)
}

/// Where the compiler of Inno Setup 6 is, for everyone or for this user.
fn inno_setup() -> Option<PathBuf> {
    let folders = [
        ("ProgramFiles(x86)", "Inno Setup 6"),
        ("ProgramFiles", "Inno Setup 6"),
        ("LOCALAPPDATA", r"Programs\Inno Setup 6"),
    ];
    let mut places = folders.iter().filter_map(|(base, folder)| {
        let base = PathBuf::from(std::env::var_os(base)?);
        Some(base.join(folder).join("ISCC.exe"))
    });
    places.find(|path| path.is_file())
}

/// The script of the setup: for the user alone, with no question of the administrator, a
/// shortcut in the menu and another on the desktop for who wants it.
fn script_of(program: &Program<'_>) -> String {
    // A brace begins a constant of the script, and a quote ends a text
    let plain = |text: &str| text.replace('{', "{{").replace('"', "'");
    let (title, author) = (plain(program.title), plain(program.author));
    let Program { name, version, .. } = program;
    let icon = program
        .icon
        .map(|path| format!("SetupIconFile={}\n", path.display()));
    // A database is the person's from the first time: a new version leaves it as it is, and
    // so does who takes the program away.
    let mut kept = String::new();
    let mut excluded = Vec::new();
    for file in program.databases {
        let file = plain(&file.replace('/', "\\"));
        let to = match file.rsplit_once('\\') {
            Some((below, _)) => format!("{{app}}\\{below}"),
            None => "{app}".to_string(),
        };
        let _ = writeln!(
            kept,
            "Source: \"{name}\\{file}\"; DestDir: \"{to}\"; \
             Flags: onlyifdoesntexist uninsneveruninstall"
        );
        excluded.push(format!("\\{file}"));
    }
    let excludes = match excluded.join(",") {
        none if none.is_empty() => none,
        files => format!(" Excludes: \"{files}\";"),
    };
    format!(
        r#"; {title}: its setup, by CrawRAD. Written again at each publish.
[Setup]
AppId={{{{{id}
AppName={title}
AppVersion={version}
AppPublisher={author}
DefaultDirName={{autopf}}\{title}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=.
OutputBaseFilename={setup}
{icon}UninstallDisplayIcon={{app}}\{name}.exe
UninstallDisplayName={title}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{{cm:CreateDesktopIcon}}"; Flags: unchecked

[Files]
Source: "{name}\*"; DestDir: "{{app}}";{excludes} Flags: ignoreversion recursesubdirs createallsubdirs
{kept}
[Icons]
Name: "{{autoprograms}}\{title}"; Filename: "{{app}}\{name}.exe"
Name: "{{autodesktop}}\{title}"; Filename: "{{app}}\{name}.exe"; Tasks: desktopicon

[Run]
Filename: "{{app}}\{name}.exe"; Description: "{{cm:LaunchProgram,{title}}}"; Flags: nowait postinstall skipifsilent
"#,
        id = identity(name),
        setup = setup_name(program),
        icon = icon.unwrap_or_default(),
    )
}

/// What Windows knows the program by: always the same for a name, so that a new version
/// takes the place of the old one.
fn identity(name: &str) -> String {
    // FNV-1a, twice from different beginnings
    let sum = |start: u64| {
        name.bytes().fold(start, |sum, byte| {
            (sum ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let (a, b) = (sum(0xcbf2_9ce4_8422_2325), sum(0x6372_6177_7261_6421));
    format!(
        "{:08X}-{:04X}-{:04X}-{:04X}-{:012X}}}",
        a >> 32,
        (a >> 16) & 0xFFFF,
        a & 0xFFFF,
        b >> 48,
        b & 0xFFFF_FFFF_FFFF
    )
}

fn make(folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("cannot make {}: {e}", folder.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let copied = std::fs::copy(from, to);
    copied.map_err(|e| format!("cannot copy {}: {e}", from.display()))?;
    Ok(())
}

#[cfg(test)]
#[path = "test/desktop_publish/test.rs"]
mod test;
