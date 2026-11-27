use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{SanctuaryError, SanctuaryResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    pub name: String,
    pub uri: String,
    pub description: String,
    pub mime_type: String,
}

#[derive(Debug, Clone, Copy)]
pub struct SkillSrc {
    pub name: &'static str,
    pub body: &'static str,
}

pub static SKILLS: &[SkillSrc] = &[SkillSrc {
    name: "sanctuarycraft-workflow",
    body: include_str!("../../../skills/sanctuarycraft-workflow/SKILL.md"),
}];

pub fn list_skills() -> Vec<SkillInfo> {
    SKILLS
        .iter()
        .map(|s| SkillInfo {
            name: s.name.to_string(),
            uri: format!("skill://{}/SKILL.md", s.name),
            description: extract_description(s.body),
            mime_type: "text/markdown".to_string(),
        })
        .collect()
}

pub fn read_skill_by_name(name: &str) -> Option<&'static str> {
    SKILLS.iter().find(|s| s.name == name).map(|s| s.body)
}

pub fn read_skill_by_uri(uri: &str) -> Option<&'static str> {
    let trimmed = uri.strip_prefix("skill://")?;
    let name = trimmed.strip_suffix("/SKILL.md")?;
    read_skill_by_name(name)
}

pub fn export_skills(dest_dir: &Path, force: bool) -> SanctuaryResult<Vec<String>> {
    let mut written = Vec::new();
    for s in SKILLS {
        let dir = dest_dir.join(s.name);
        std::fs::create_dir_all(&dir)?;
        let file = dir.join("SKILL.md");
        if file.exists() && !force {
            return Err(SanctuaryError::InvalidInput(format!(
                "refusing to overwrite existing {} without --force",
                file.display()
            )));
        }
        std::fs::write(&file, s.body)?;
        written.push(file.display().to_string());
    }
    Ok(written)
}

pub fn combined_skills_prompt() -> String {
    let mut out = String::new();
    for s in SKILLS {
        out.push_str(s.body);
        out.push('\n');
    }
    out
}

fn extract_description(body: &str) -> String {
    for line in body.lines().take(12) {
        if let Some(rest) = line.strip_prefix("description:") {
            return rest.trim().trim_matches('"').to_string();
        }
    }
    "SanctuaryCraft bundled skill".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_skills_have_valid_frontmatter_and_uri_lookup() {
        let list = list_skills();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "sanctuarycraft-workflow");
        assert!(list[0].description.len() <= 200);
        assert!(read_skill_by_uri("skill://sanctuarycraft-workflow/SKILL.md").is_some());
        assert!(read_skill_by_uri("skill://missing/SKILL.md").is_none());
    }
}
