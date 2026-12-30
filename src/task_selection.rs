// Cobble Build Automation
// Copyright (C) 2024 Jeremiah Darais
//
// This program is licensed under the GPLv3.0 license (https://github.com/jdarais/cobble/blob/main/COPYING)

use std::{path::Path, sync::Arc};

use crate::config::find_nearest_project_dir;
use crate::query::{find_envs_for_query, find_tasks_for_query};
use crate::resolve::project_path_to_project_name;
use crate::workspace::Workspace;

pub fn compute_selected_tasks(
    task_queries: &Vec<&str>,
    workspace: &Workspace,
    cwd: &Path,
    ws_dir: &Path,
    include_hidden: bool
) -> anyhow::Result<Vec<Arc<str>>> {
    let project_dir = find_nearest_project_dir(cwd, ws_dir)?;
    let project_name = project_path_to_project_name(project_dir.as_path())?;

    let selected_tasks = match task_queries.len() {
        0 => vec![project_name.into()],
        _ => find_tasks_for_query(
            &workspace,
            project_name.as_str(),
            task_queries.iter().copied(),
            include_hidden
        )?,
    };

    Ok(selected_tasks)
}

pub fn compute_selected_envs(
    env_queries: &Vec<&str>,
    workspace: &Workspace,
    cwd: &Path,
    ws_dir: &Path,
) -> anyhow::Result<Vec<Arc<str>>> {
    let project_dir = find_nearest_project_dir(cwd, ws_dir)?;
    let project_name = project_path_to_project_name(project_dir.as_path())?;

    let selected_tasks = match env_queries.len() {
        0 => vec![project_name.into()],
        _ => find_envs_for_query(
            &workspace,
            project_name.as_str(),
            env_queries.iter().copied(),
        )?,
    };

    Ok(selected_tasks)
}


#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, io::Write};
    use std::sync::Arc;
    use std::fs;

    use tempfile::TempDir;

    use super::*;
    use crate::workspace::{Task, Workspace};

    fn create_minimal_workspace(ws_dir: &Path) -> anyhow::Result<Workspace> {
        let project1_path = ws_dir.join("project1");
        fs::create_dir(&project1_path)?;
        let project1_config = r#"
            task {
                name = "task1",
                actions = { function (c) print("task1") end },
            }

            task {
                name = "task1",
                actions = { function (c) print("task2") end },
            }
        "#;

        {
            let mut project1_file = fs::File::create(project1_path.join("project.lua"))?;
            project1_file.write(project1_config.as_bytes())?;
        }

        let project2_path = ws_dir.join("project2");
        fs::create_dir(&project2_path)?;
        let project2_config = r#"
            task {
                name = "task1",
                actions = { function (c) print("task1") end },
            }
        "#;
        {
            let mut project2_file = fs::File::create(project2_path.join("project.lua"))?;
            project2_file.write(project2_config.as_bytes())?;
        }

        let mut tasks: BTreeMap<Arc<str>, Arc<Task>> = BTreeMap::new();
        tasks.insert(
            String::from("/project1/task1").into(),
            Arc::new(Default::default()),
        );
        tasks.insert(
            String::from("/project1/task2").into(),
            Arc::new(Default::default()),
        );
        tasks.insert(
            String::from("/project2/task1").into(),
            Arc::new(Default::default()),
        );

        Ok(Workspace {
            tasks: tasks,
            build_envs: BTreeMap::new(),
            tools: BTreeMap::new(),
            file_providers: BTreeMap::new(),
        })
    }

    #[test]
    fn test_empty_args_returns_project_name() -> anyhow::Result<()> {
        let ws_dir = TempDir::new()?;

        let ws = create_minimal_workspace(&ws_dir.path())?;

        let cwd = ws_dir.path().join("project1");

        let tasks = compute_selected_tasks(
            &Vec::new(),
            &ws,
            &cwd,
            ws_dir.path(),
            true
        )?;

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].as_ref(), "/project1");

        Ok(())
    }

    #[test]
    fn test_empty_args_in_ws_root_returns_slash() -> anyhow::Result<()> {
        let ws_dir = TempDir::new()?;

        let ws = create_minimal_workspace(&ws_dir.path())?;

        let tasks = compute_selected_tasks(
            &Vec::new(),
            &ws,
            &ws_dir.path(),
            ws_dir.path(),
            true
        )?;

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].as_ref(), "/");

        Ok(())
    }

}
