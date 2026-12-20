use super::*;
use std::path::Path;

#[test]
fn drops_argv0_and_appends_gpu_reset_flag() {
    let args = vec!["crawrad-ide.exe".to_string()];
    assert_eq!(reopen_args(&args, None), vec![GPU_RESET_FLAG]);
}

#[test]
fn drops_previous_reopened_after_flags() {
    let args = vec![
        "crawrad-ide.exe".to_string(),
        "--reopened-after=gpu-reset".to_string(),
        "--reopened-after".to_string(),
        "C:\\proj".to_string(),
    ];
    assert_eq!(
        reopen_args(&args, Some(Path::new("C:\\other"))),
        vec!["C:\\proj", GPU_RESET_FLAG]
    );
}

#[test]
fn adds_project_when_no_positional_argument_is_present() {
    let args = vec!["crawrad-ide.exe".to_string(), "--some-flag".to_string()];
    assert_eq!(
        reopen_args(&args, Some(Path::new("C:\\proj"))),
        vec!["--some-flag", "C:\\proj", GPU_RESET_FLAG]
    );
}

#[test]
fn keeps_existing_positional_argument_over_project() {
    let args = vec!["crawrad-ide.exe".to_string(), "C:\\cli_proj".to_string()];
    assert_eq!(
        reopen_args(&args, Some(Path::new("C:\\open_proj"))),
        vec!["C:\\cli_proj", GPU_RESET_FLAG]
    );
}
