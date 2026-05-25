use zed_extension_api::{self as zed, LanguageServerId, Result};

struct SourceryExtension;

impl zed::Extension for SourceryExtension {
    fn new() -> Self {
        SourceryExtension
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = worktree.which("sourcery").ok_or_else(|| {
            "sourcery not found on PATH. Install with: pip install sourcery-cli".to_string()
        })?;

        Ok(zed::Command {
            command: binary,
            args: vec!["lsp".to_string()],
            env: Default::default(),
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let token = worktree
            .shell_env()
            .iter()
            .find(|(k, _)| k == "SOURCERY_TOKEN")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();

        Ok(Some(zed::serde_json::json!({ "token": token })))
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let token = std::env::var("SOURCERY_TOKEN").unwrap_or_else(|_| "".to_string());

        Ok(Some(zed::serde_json::json!({
            "token": token,
            "extension_version": "zed 0.0.1",
            "editor_version": "zed"
        })))
    }
}

zed::register_extension!(SourceryExtension);
