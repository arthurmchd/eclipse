use std::collections::HashMap;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use super::{RiotError, RiotResult};
use crate::platform::windows::shell_launch::{self, ShellRequest, SHOW_HIDDEN, SHOW_NORMAL};
use crate::platform::windows::windows_environment::environment_for_riot;

const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub type Starter<'a> = &'a dyn Fn(&LaunchPlan) -> io::Result<()>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub exe: String,
    pub args: Vec<String>,
    pub hidden: bool,
    pub flags: u32,
    pub environment: HashMap<String, String>,
    pub directory: String,
    pub show: i32,
}

pub fn plan(exe: &str, visible: bool, environment: HashMap<String, String>) -> LaunchPlan {
    let flags = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | if visible { 0 } else { CREATE_NO_WINDOW };
    LaunchPlan {
        exe: exe.to_string(),
        args: if visible { Vec::new() } else { vec!["--headless".to_string()] },
        hidden: !visible,
        flags,
        environment,
        directory: Path::new(exe).parent().map(|folder| folder.to_string_lossy().into_owned()).unwrap_or_default(),
        show: if visible { SHOW_NORMAL } else { SHOW_HIDDEN },
    }
}

pub fn launch_with(exe: &str, visible: bool, spawn: Starter) -> RiotResult<()> {
    spawn(&plan(exe, visible, environment_for_riot())).map_err(|_| RiotError::new("Could not start the Riot Client. Check its path and Windows permissions"))
}

pub fn start(plan: &LaunchPlan, through_explorer: Starter, direct: Starter) -> io::Result<()> {
    match through_explorer(plan) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => Err(error),
        Err(_) => direct(plan),
    }
}

pub fn spawn_through_explorer(plan: &LaunchPlan) -> io::Result<()> {
    shell_launch::open_through_explorer(&ShellRequest { exe: plan.exe.clone(), args: plan.args.join(" "), directory: plan.directory.clone(), show: plan.show })
}

pub fn spawn_detached(plan: &LaunchPlan) -> io::Result<()> {
    Command::new(&plan.exe)
        .args(&plan.args)
        .env_clear()
        .envs(&plan.environment)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(plan.flags)
        .spawn()
        .map(|_| ())
}

pub fn launch_client(exe: &str, visible: bool) -> RiotResult<()> {
    launch_with(exe, visible, &|plan| start(plan, &spawn_through_explorer, &spawn_detached))
}
