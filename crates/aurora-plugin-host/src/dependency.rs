use std::collections::HashMap;

use aurora_plugin_sdk::PluginMetadata;
use semver::VersionReq;

use crate::error::{HostError, Result};

/// ロード対象プラグイン群の依存関係を検査する。
/// 「循環依存の検出」と「バージョン要求の充足チェック」の両方を行う。
pub fn validate_dependencies(all: &[PluginMetadata]) -> Result<()> {
    let by_id: HashMap<&str, &PluginMetadata> =
        all.iter().map(|m| (m.id.as_str(), m)).collect();

    for meta in all {
        for dep in &meta.dependencies {
            let Some(found) = by_id.get(dep.id.as_str()) else {
                return Err(HostError::DependencyUnresolved {
                    plugin: meta.id.clone(),
                    dependency: dep.id.clone(),
                    version_req: dep.version_req.clone(),
                });
            };

            let req = VersionReq::parse(&dep.version_req).map_err(|_| HostError::DependencyUnresolved {
                plugin: meta.id.clone(),
                dependency: dep.id.clone(),
                version_req: dep.version_req.clone(),
            })?;

            if !req.matches(&found.version) {
                return Err(HostError::VersionConflict {
                    plugin: meta.id.clone(),
                    dependency: dep.id.clone(),
                    version_req: dep.version_req.clone(),
                    found: found.version.to_string(),
                });
            }
        }
    }

    detect_cycles(all, &by_id)
}

fn detect_cycles(all: &[PluginMetadata], by_id: &HashMap<&str, &PluginMetadata>) -> Result<()> {
    #[derive(PartialEq)]
    enum Mark { Visiting, Done }
    let mut marks: HashMap<&str, Mark> = HashMap::new();

    fn visit<'a>(
        id: &'a str,
        by_id: &HashMap<&'a str, &'a PluginMetadata>,
        marks: &mut HashMap<&'a str, Mark>,
    ) -> Result<()> {
        match marks.get(id) {
            Some(Mark::Done) => return Ok(()),
            Some(Mark::Visiting) => {
                return Err(HostError::DependencyUnresolved {
                    plugin: id.to_string(),
                    dependency: "<cycle>".into(),
                    version_req: "*".into(),
                });
            }
            None => {}
        }
        marks.insert(id, Mark::Visiting);
        if let Some(meta) = by_id.get(id) {
            for dep in &meta.dependencies {
                visit(&dep.id, by_id, marks)?;
            }
        }
        marks.insert(id, Mark::Done);
        Ok(())
    }

    for meta in all {
        visit(&meta.id, by_id, &mut marks)?;
    }
    Ok(())
}

/// 依存関係に基づき、ロード順序(依存されている側が先)を決定する。
/// トポロジカルソート。循環がある場合は事前の`validate_dependencies`で弾かれている前提。
pub fn topological_order(all: &[PluginMetadata]) -> Vec<String> {
    let by_id: HashMap<&str, &PluginMetadata> = all.iter().map(|m| (m.id.as_str(), m)).collect();
    let mut order = Vec::new();
    let mut visited = HashMap::new();

    fn visit<'a>(
        id: &'a str,
        by_id: &HashMap<&'a str, &'a PluginMetadata>,
        visited: &mut HashMap<&'a str, bool>,
        order: &mut Vec<String>,
    ) {
        if visited.contains_key(id) {
            return;
        }
        visited.insert(id, true);
        if let Some(meta) = by_id.get(id) {
            for dep in &meta.dependencies {
                visit(&dep.id, by_id, visited, order);
            }
        }
        order.push(id.to_string());
    }

    for meta in all {
        visit(&meta.id, &by_id, &mut visited, &mut order);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use aurora_plugin_sdk::PluginDependency;
    use semver::Version;

    fn meta(id: &str, version: &str, deps: &[(&str, &str)]) -> PluginMetadata {
        PluginMetadata {
            id: id.into(),
            name: id.into(),
            version: Version::parse(version).unwrap(),
            authors: vec![],
            dependencies: deps.iter().map(|(d, v)| PluginDependency {
                id: d.to_string(),
                version_req: v.to_string(),
            }).collect(),
            capabilities: vec![],
            signature: None,
        }
    }

    #[test]
    fn no_dependencies_is_valid() {
        let all = vec![meta("a", "1.0.0", &[])];
        assert!(validate_dependencies(&all).is_ok());
    }

    #[test]
    fn satisfied_dependency_is_valid() {
        let all = vec![
            meta("a", "1.0.0", &[("b", "^1.0")]),
            meta("b", "1.2.0", &[]),
        ];
        assert!(validate_dependencies(&all).is_ok());
    }

    #[test]
    fn missing_dependency_is_error() {
        let all = vec![meta("a", "1.0.0", &[("missing", "^1.0")])];
        assert!(matches!(validate_dependencies(&all), Err(HostError::DependencyUnresolved { .. })));
    }

    #[test]
    fn version_mismatch_is_error() {
        let all = vec![
            meta("a", "1.0.0", &[("b", "^2.0")]),
            meta("b", "1.0.0", &[]),
        ];
        assert!(matches!(validate_dependencies(&all), Err(HostError::VersionConflict { .. })));
    }

    #[test]
    fn circular_dependency_is_detected() {
        let all = vec![
            meta("a", "1.0.0", &[("b", "^1.0")]),
            meta("b", "1.0.0", &[("a", "^1.0")]),
        ];
        assert!(validate_dependencies(&all).is_err());
    }

    #[test]
    fn topological_order_respects_dependencies() {
        let all = vec![
            meta("a", "1.0.0", &[("b", "^1.0")]),
            meta("b", "1.0.0", &[]),
        ];
        let order = topological_order(&all);
        let pos_a = order.iter().position(|x| x == "a").unwrap();
        let pos_b = order.iter().position(|x| x == "b").unwrap();
        assert!(pos_b < pos_a, "b(依存先)はa(依存元)より先にロードされるべき");
    }
}