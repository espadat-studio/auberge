//! A directory a role sweeps belongs to that role alone.
//!
//! A sweep is a `find` whose matches a later task deletes. It spares only the
//! artifact its own role pins, so two roles sweeping one directory delete each
//! other's: stirling's deploy removed the JRE grimmory's unit still named, and
//! grimmory went down at its next restart three days later.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_yaml::{Mapping, Value};

mod common;

use common::{all_roles, defaults, field, resolve, role_tasks, strings};

fn module<'a>(task: &'a Mapping, name: &str) -> Option<&'a Mapping> {
    field(task, name).and_then(Value::as_mapping)
}

fn resolve_dir(raw: &str, vars: &BTreeMap<String, String>) -> String {
    let resolved = match raw.strip_suffix(" | dirname }}") {
        Some(inner) => Path::new(&resolve(&format!("{inner} }}}}"), vars))
            .parent()
            .unwrap_or_else(|| panic!("`{raw}` has no parent"))
            .display()
            .to_string(),
        None => resolve(raw, vars),
    };
    assert!(
        !resolved.contains("{{"),
        "`{raw}` does not resolve from the role's defaults, so this fence cannot tell whether \
         another role sweeps the same directory"
    );
    resolved
}

fn swept_by(role: &str) -> BTreeSet<String> {
    let tasks = role_tasks(role);
    let vars = defaults(role);
    let deletes_matches_of = |register: &str| {
        tasks.iter().any(|task| {
            module(&task.body, "ansible.builtin.file")
                .and_then(|file| field(file, "state"))
                .and_then(Value::as_str)
                == Some("absent")
                && field(&task.body, "loop")
                    .and_then(Value::as_str)
                    .is_some_and(|items| items.contains(&format!("{register}.files")))
        })
    };
    tasks
        .iter()
        .filter(|task| {
            field(&task.body, "register")
                .and_then(Value::as_str)
                .is_some_and(deletes_matches_of)
        })
        .filter_map(|task| module(&task.body, "ansible.builtin.find"))
        .flat_map(|find| strings(field(find, "paths")))
        .map(|raw| resolve_dir(&raw, &vars))
        .collect()
}

#[test]
fn test_no_two_roles_sweep_the_same_directory() {
    let mut sweepers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for role in all_roles() {
        for dir in swept_by(&role) {
            sweepers.entry(dir).or_default().push(role.clone());
        }
    }
    sweepers.retain(|_, roles| roles.len() > 1);
    assert!(
        sweepers.is_empty(),
        "each of these roles deletes what the others installed there: {sweepers:#?}"
    );
}

#[test]
fn test_the_fence_sees_both_jre_sweeps() {
    for role in ["grimmory", "stirling"] {
        let java_home = resolve(&format!("{{{{ {role}_java_home }}}}"), &defaults(role));
        let parent = Path::new(&java_home)
            .parent()
            .expect("java_home has a parent");
        assert!(
            swept_by(role).contains(&parent.display().to_string()),
            "{role} sweeps superseded JREs out of {}, and the fence missed it",
            parent.display()
        );
    }
}
