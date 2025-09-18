use std::{
    path::Path,
    process::{Command, Stdio},
};

use anyhow::{bail, Result};

use crate::{
    commands::get_binary_name,
    config::ProjectFygConfig,
    dirs::FygDirs,
    version::get_full_version,
};

static PROJECT_GODOT_NAME: &str = "project.godot";

pub fn cmd(scene: Option<&Path>, project_fyg_dir: &Path) -> Result<()> {
    let project_config = ProjectFygConfig::load(project_fyg_dir)?;
    let godot_dir = if let Some(dir) = &project_config.root {
        if dir.is_relative() {
            project_fyg_dir.join(dir)
        } else {
            dir.clone()
        }
    } else {
        project_fyg_dir.to_owned()
    };

    // Check for project.godot in this directory.
    let project_godot_path = godot_dir.join(PROJECT_GODOT_NAME);
    if !project_godot_path.is_file() {
        bail!("No {} file in {}.", PROJECT_GODOT_NAME, godot_dir.display());
    }

    let fyg_dirs = FygDirs::get();

    // Check that the project's Godot version is installed.
    let full_version = get_full_version(&project_config.version);
    let bin_name = get_binary_name(&full_version);
    let bin_path = fyg_dirs.engines_data()
        .join(&full_version)
        .join(bin_name);
    if !bin_path.is_file() {
        bail!("Can't run project. Godot version {} is not installed.", &project_config.version);
    }

    // Run Godot with the given project!
    println!("Running project with: {}", bin_path.to_string_lossy());
    let mut command = Command::new(&bin_path);
    command
        .arg("--path")
        .arg(&godot_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(scene) = scene {
        if !scene.is_file() {
            bail!("Can't run scene \"{}\". No such file exists.", scene.to_string_lossy());
        }
        command
            .arg("--scene")
            .arg(scene);
    }
    command.spawn()?;

    Ok(())
}
