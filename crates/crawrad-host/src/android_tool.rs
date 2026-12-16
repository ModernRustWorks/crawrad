//! Agent-facing `android.*` MCP operations backed by [`AndroidRun`].

use std::path::Path;

use crawrad_project::android_run::{
    self, AndroidRun, Device, app_id_for, explain_failure, setup_status,
};
use crawrad_project::platforms::{PlatformFamily, families_of_member};
use serde_json::{Value, json};

/// All `android.*` MCP tool names in catalogue order.
///
/// # Examples
///
/// ```rust
/// use crawrad_host::android_tool::TOOLS;
///
/// assert_eq!(TOOLS.len(), 7);
/// assert!(TOOLS.contains(&"android.run"));
/// ```
pub const TOOLS: [&str; 7] = [
    "android.setup",
    "android.devices",
    "android.start_emulator",
    "android.run",
    "android.stop",
    "android.log",
    "android.clear_log",
];

/// What one `android.*` tool answers: its JSON, or the refusal it teaches.
pub type Answer = Result<Value, String>;

/// The open project as the IDE knows it: the Cargo workspace root (where
/// the packager runs and `target/` lives), the member folder (whose manifest
/// says which platforms it builds for) and the package name.
///
/// # Examples
///
/// ```rust
/// use std::path::Path;
/// use crawrad_host::android_tool::Project;
///
/// let project: Project<'_> = (Path::new("/ws"), Path::new("/ws/app"), "app");
/// assert_eq!(project.2, "app");
/// ```
pub type Project<'a> = (&'a Path, &'a Path, &'a str);

/// Executes one `android.*` tool against `run`.
///
/// Returns `None` when `name` is not one of [`TOOLS`].
///
/// # Examples
///
/// ```no_run
/// use crawrad_host::android_tool::run;
/// use crawrad_project::android_run::AndroidRun;
/// use serde_json::json;
///
/// let mut runner = AndroidRun::default();
/// let out = run(&mut runner, None, "android.devices", &json!({}));
/// assert!(out.is_some());
/// ```
pub fn run(
    run: &mut AndroidRun,
    project: Option<Project<'_>>,
    name: &str,
    args: &Value,
) -> Option<Result<Value, String>> {
    let answer = match name {
        "android.setup" => setup(),
        "android.devices" => list_devices(),
        "android.start_emulator" => start_emulator(args),
        "android.run" => run_project(run, project, args),
        "android.stop" => stop(run),
        "android.log" => log(run, args),
        "android.clear_log" => clear_log(run),
        _ => return None,
    };
    Some(answer)
}

fn setup() -> Result<Value, String> {
    let items: Vec<Value> = setup_status()
        .into_iter()
        .map(|item| {
            json!({
                "key": item.key,
                "label": item.label,
                "size": item.size,
                "installed": item.installed,
                "optional": item.optional,
            })
        })
        .collect();
    Ok(json!({ "items": items }))
}

fn list_devices() -> Result<Value, String> {
    let devs = android_run::devices()?;
    let avds = android_run::avds();
    let devices_json: Vec<Value> = devs
        .into_iter()
        .map(|d| {
            json!({
                "serial": d.serial,
                "state": d.state,
                "model": d.model,
                "emulator": d.emulator,
            })
        })
        .collect();
    Ok(json!({
        "devices": devices_json,
        "avds": avds,
    }))
}

fn start_emulator(args: &Value) -> Result<Value, String> {
    let known = android_run::avds();
    let avd = args["avd"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            if known.is_empty() {
                "`avd` is required; no AVDs are configured".to_string()
            } else {
                format!("`avd` is required. Known AVDs: {}", known.join(", "))
            }
        })?;

    if !known.iter().any(|k| k == avd) {
        return Err(if known.is_empty() {
            format!("Unknown AVD '{avd}'. No AVDs are configured.")
        } else {
            format!("Unknown AVD '{avd}'. Known AVDs: {}", known.join(", "))
        });
    }

    android_run::start_emulator(avd)?;
    Ok(json!({
        "started": avd,
        "said": format!("started emulator {avd}"),
    }))
}

fn pick_device(devs: Vec<Device>, serial: Option<&str>) -> Result<Device, String> {
    if let Some(wanted) = serial {
        let Some(dev) = devs.iter().find(|d| d.serial == wanted).cloned() else {
            if devs.is_empty() {
                return Err(explain_failure("no devices/emulators found"));
            }
            let listed: Vec<String> = devs
                .iter()
                .map(|d| format!("{} ({})", d.serial, d.state))
                .collect();
            return Err(format!(
                "Unknown device '{wanted}'. Connected devices: {}",
                listed.join(", ")
            ));
        };
        if dev.state == "unauthorized" {
            return Err(explain_failure("unauthorized"));
        }
        if dev.state != "device" {
            return Err(format!(
                "device {} is in state '{}', not 'device'",
                dev.serial, dev.state
            ));
        }
        return Ok(dev);
    }

    let ready: Vec<Device> = devs
        .iter()
        .filter(|d| d.state == "device")
        .cloned()
        .collect();
    match ready.len() {
        1 => ready
            .into_iter()
            .next()
            .ok_or_else(|| explain_failure("no devices/emulators found")),
        0 => {
            if devs.iter().any(|d| d.state == "unauthorized") {
                Err(explain_failure("unauthorized"))
            } else {
                Err(explain_failure("no devices/emulators found"))
            }
        }
        _ => {
            let listed: Vec<String> = ready
                .iter()
                .map(|d| {
                    if d.model.is_empty() {
                        d.serial.clone()
                    } else {
                        format!("{} ({})", d.serial, d.model)
                    }
                })
                .collect();
            Err(format!(
                "several Android devices are connected ({}); pass `serial` to choose one",
                listed.join(", ")
            ))
        }
    }
}

fn run_project(
    run: &mut AndroidRun,
    project: Option<Project<'_>>,
    args: &Value,
) -> Result<Value, String> {
    let Some((root, member, package)) = project else {
        return Err("no project open — open a Mobile project first".to_string());
    };
    if !families_of_member(member).contains(&PlatformFamily::Mobile) {
        return Err(
            "this project does not build for Android — it was not created as a Mobile app"
                .to_string(),
        );
    }

    if run.busy() {
        return Err(
            "an Android run is already in progress — wait for it or call android.stop".to_string(),
        );
    }
    let devs = android_run::devices()?;
    let serial = args["serial"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let device = pick_device(devs, serial)?;
    let status = run.start(root, package, &device);
    let app_id = app_id_for(package);
    Ok(json!({
        "started": true,
        "serial": device.serial,
        "app_id": app_id,
        "status": status,
        "said": status,
    }))
}

fn stop(run: &mut AndroidRun) -> Result<Value, String> {
    let stopped = run.stop();
    let said = if stopped {
        "stopped Android app"
    } else {
        "no Android app is running"
    };
    Ok(json!({
        "stopped": stopped,
        "said": said,
    }))
}

fn log(run: &AndroidRun, args: &Value) -> Result<Value, String> {
    let count = args["lines"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(200);
    Ok(json!({
        "running": run.running(),
        "lines": run.log_tail(count),
    }))
}

fn clear_log(run: &mut AndroidRun) -> Result<Value, String> {
    run.clear_log();
    Ok(json!({
        "cleared": true,
        "said": "cleared Android log",
    }))
}

#[cfg(test)]
#[path = "test/android_tool/test.rs"]
mod android_tool_test;
