use tempfile::TempDir;
use std::fs;
use cadence_project::{LibraryScope, ProjectError};
use cadence_project::init::init_project;
use cadence_project::discover::is_cadence_project;
use cadence_project::resolve::{resolve_skill, resolve_prompt};
use cadence_project::library::list_skills;

// ── init_project ──────────────────────────────────────────────────────

#[test]
fn test_init_project_creates_correct_directory_structure() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    init_project(project_path, "test-project").unwrap();

    // Verify .cadence directory exists
    assert!(project_path.join(".cadence").is_dir());

    // Verify all subdirectories
    let expected_subdirs = ["jobs", "pipelines", "skills", "prompts", "commands", "logs", "results"];
    for subdir in &expected_subdirs {
        let dir = project_path.join(".cadence").join(subdir);
        assert!(dir.is_dir(), "Expected directory .cadence/{} to exist", subdir);
    }

    // Verify project.yaml was created
    let project_yaml = project_path.join(".cadence").join("project.yaml");
    assert!(project_yaml.is_file());

    // Verify project.yaml content
    let content = fs::read_to_string(&project_yaml).unwrap();
    assert!(content.contains("test-project"), "project.yaml should contain project name");
}

#[test]
fn test_init_project_is_idempotent() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    // Initialize twice
    init_project(project_path, "test-project").unwrap();

    // Modify project.yaml to verify it's not overwritten
    let project_yaml = project_path.join(".cadence").join("project.yaml");
    let original_content = fs::read_to_string(&project_yaml).unwrap();

    // Add a custom field by appending
    let modified_content = format!("{}# custom comment\n", original_content);
    fs::write(&project_yaml, &modified_content).unwrap();

    // Init again
    init_project(project_path, "different-name").unwrap();

    // project.yaml should NOT be overwritten (idempotent)
    let after_reinit = fs::read_to_string(&project_yaml).unwrap();
    assert_eq!(after_reinit, modified_content, "project.yaml should not be overwritten on re-init");

    // Directories should still exist
    assert!(project_path.join(".cadence").join("skills").is_dir());
}

// ── is_cadence_project ────────────────────────────────────────────────

#[test]
fn test_is_cadence_project_detection_positive() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    // Not a project yet
    assert!(!is_cadence_project(project_path));

    // Initialize it
    init_project(project_path, "test").unwrap();

    // Now it should be detected
    assert!(is_cadence_project(project_path));
}

#[test]
fn test_is_cadence_project_detection_negative() {
    let tmp = TempDir::new().unwrap();
    assert!(!is_cadence_project(tmp.path()));
}

#[test]
fn test_is_cadence_project_partial_structure() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    // Create .cadence dir but no project.yaml
    fs::create_dir_all(project_path.join(".cadence")).unwrap();
    assert!(!is_cadence_project(project_path));
}

// ── resolve_skill ─────────────────────────────────────────────────────

#[test]
fn test_resolve_skill_prefers_project_over_global() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    // Create project skill
    let project_skill_dir = project_path.join(".cadence").join("skills").join("code-review");
    fs::create_dir_all(&project_skill_dir).unwrap();
    fs::write(project_skill_dir.join("PROMPT.md"), "# Project Code Review\nReview code.").unwrap();

    // Note: we can't easily set up a global skill in ~/.cadence for this test
    // without potentially polluting the real filesystem, but we can verify
    // the project skill is found first.

    let result = resolve_skill(project_path, "code-review").unwrap();
    assert_eq!(result, project_skill_dir);
}

#[test]
fn test_resolve_skill_falls_back_to_global() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();
    init_project(project_path, "test").unwrap();

    // Create a global skill in the cadence home
    let global_skills_dir = cadence_config::cadence_home().join("global").join("skills").join("global-test-skill-xyz");
    fs::create_dir_all(&global_skills_dir).unwrap();
    fs::write(global_skills_dir.join("PROMPT.md"), "# Global Skill\nA global skill.").unwrap();

    // No project skill exists, should fall back to global
    let result = resolve_skill(project_path, "global-test-skill-xyz").unwrap();
    assert_eq!(result, global_skills_dir);

    // Cleanup
    let _ = fs::remove_dir_all(&global_skills_dir);
}

#[test]
fn test_resolve_skill_not_found_returns_error() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();
    init_project(project_path, "test").unwrap();

    let result = resolve_skill(project_path, "nonexistent-skill-abc123");
    assert!(result.is_err());
    match result.unwrap_err() {
        ProjectError::SkillNotFound { skill_ref } => {
            assert_eq!(skill_ref, "nonexistent-skill-abc123");
        }
        other => panic!("Expected SkillNotFound, got: {:?}", other),
    }
}

// ── resolve_prompt ────────────────────────────────────────────────────

#[test]
fn test_resolve_prompt_with_file_path() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    // Create a prompt file relative to project
    let prompt_file = project_path.join("my-prompt.md");
    fs::write(&prompt_file, "Summarize the following: {{input}}").unwrap();

    let result = resolve_prompt(project_path, "./my-prompt.md").unwrap();
    assert_eq!(result, "Summarize the following: {{input}}");
}

#[test]
fn test_resolve_prompt_with_absolute_path() {
    let tmp = TempDir::new().unwrap();

    // Create a prompt file at an absolute path
    let prompt_file = tmp.path().join("absolute-prompt.md");
    fs::write(&prompt_file, "Absolute prompt content").unwrap();

    let any_project_path = tmp.path();
    let result = resolve_prompt(any_project_path, &prompt_file.display().to_string()).unwrap();
    assert_eq!(result, "Absolute prompt content");
}

#[test]
fn test_resolve_prompt_with_inline_string() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    let result = resolve_prompt(project_path, "Tell me about Rust programming").unwrap();
    assert_eq!(result, "Tell me about Rust programming");
}

#[test]
fn test_resolve_prompt_file_not_found() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();

    let result = resolve_prompt(project_path, "./nonexistent-prompt.md");
    assert!(result.is_err());
    match result.unwrap_err() {
        ProjectError::PromptNotFound { path } => {
            assert!(path.contains("nonexistent-prompt.md"));
        }
        other => panic!("Expected PromptNotFound, got: {:?}", other),
    }
}

// ── list_skills ───────────────────────────────────────────────────────

#[test]
fn test_list_skills_combines_project_and_global_deduplicates() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();
    init_project(project_path, "test").unwrap();

    // Create project skills
    let skill1_dir = project_path.join(".cadence").join("skills").join("shared-skill");
    fs::create_dir_all(&skill1_dir).unwrap();
    fs::write(skill1_dir.join("PROMPT.md"), "# Project Shared Skill").unwrap();

    let skill2_dir = project_path.join(".cadence").join("skills").join("project-only");
    fs::create_dir_all(&skill2_dir).unwrap();
    fs::write(skill2_dir.join("PROMPT.md"), "# Project Only Skill").unwrap();

    // Create global skills (including one that shadows a project skill)
    let global_shared = cadence_config::cadence_home().join("global").join("skills").join("shared-skill");
    fs::create_dir_all(&global_shared).unwrap();
    fs::write(global_shared.join("PROMPT.md"), "# Global Shared Skill").unwrap();

    let global_only = cadence_config::cadence_home().join("global").join("skills").join("global-only-test-xyz");
    fs::create_dir_all(&global_only).unwrap();
    fs::write(global_only.join("PROMPT.md"), "# Global Only Skill").unwrap();

    let items = list_skills(project_path).unwrap();

    // Check that shared-skill appears exactly once, from project scope
    let shared: Vec<_> = items.iter().filter(|i| i.id == "shared-skill").collect();
    assert_eq!(shared.len(), 1, "shared-skill should appear exactly once");
    assert_eq!(shared[0].scope, LibraryScope::Project, "shared-skill should be from project scope");

    // Check project-only skill exists
    let project_only: Vec<_> = items.iter().filter(|i| i.id == "project-only").collect();
    assert_eq!(project_only.len(), 1);
    assert_eq!(project_only[0].scope, LibraryScope::Project);

    // Check global-only skill exists
    let global_only_items: Vec<_> = items.iter().filter(|i| i.id == "global-only-test-xyz").collect();
    assert_eq!(global_only_items.len(), 1);
    assert_eq!(global_only_items[0].scope, LibraryScope::Global);

    // Cleanup global skills we created
    let _ = fs::remove_dir_all(&global_shared);
    let _ = fs::remove_dir_all(&global_only);
}

#[test]
fn test_list_skills_reads_description_from_prompt_md() {
    let tmp = TempDir::new().unwrap();
    let project_path = tmp.path();
    init_project(project_path, "test").unwrap();

    let skill_dir = project_path.join(".cadence").join("skills").join("described-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("PROMPT.md"), "# My Skill Description\nMore details here.").unwrap();

    let items = list_skills(project_path).unwrap();
    let item = items.iter().find(|i| i.id == "described-skill").unwrap();
    assert_eq!(item.description, Some("My Skill Description".to_string()));
}
