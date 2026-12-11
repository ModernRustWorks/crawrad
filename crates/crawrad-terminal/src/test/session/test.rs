//! Where each shell starts.
use super::*;

/// **A shell opens in the project, not in the IDE's own source.**
///
/// The panel handed WSL `/mnt/d/CrawRAD` and Git Bash `/d/CrawRAD` as
/// literals from a mockup, so both opened in the folder CrawRAD was built
/// from, whatever project was open. The folder is the project's, put in the
/// form each shell reads.
#[test]
fn each_shell_opens_in_the_folder_it_was_given() {
    let project = r"E:\Clients\shop\app";
    assert_eq!(ShellType::Wsl.cwd_for(project), "/mnt/e/Clients/shop/app");
    assert_eq!(ShellType::GitBash.cwd_for(project), "/e/Clients/shop/app");
    for shell in [ShellType::Pwsh, ShellType::Cmd] {
        assert_eq!(
            shell.cwd_for(project),
            project,
            "{shell:?} reads Windows paths"
        );
    }
    for shell in ShellType::ALL {
        assert!(
            !shell.cwd_for(project).contains("CrawRAD"),
            "{shell:?} must not fall back to the IDE's own folder"
        );
    }
}

/// **The root of a drive is the root, not an empty path.**
#[test]
fn the_root_of_a_drive_stays_a_root() {
    assert_eq!(ShellType::Wsl.cwd_for(r"D:\"), "/mnt/d");
    assert_eq!(ShellType::GitBash.cwd_for("D:"), "/d");
}
