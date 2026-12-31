use crate::{CredentialsConfig, run_aws};
use anyhow::{Context, Result, anyhow};
use clap::{Subcommand, ValueEnum};
use serde::Deserialize;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

#[derive(Debug, Subcommand)]
pub enum KeyCommand {
    /// List the access keys of an IAM user (never their secrets).
    List {
        #[arg(long)]
        user: String,
    },
    /// Create an access key and save it to a new private file.
    Create {
        #[arg(long)]
        user: String,
        /// New file (mode 600) in KEY=VALUE format; existing paths are rejected.
        #[arg(long)]
        output: PathBuf,
    },
    /// Activate or deactivate an access key.
    SetStatus {
        #[arg(long)]
        user: String,
        id: String,
        status: KeyStatus,
    },
    /// Delete an access key; this cannot be undone.
    Delete {
        #[arg(long)]
        user: String,
        id: String,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum KeyStatus {
    Active,
    Inactive,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CreatedKeyResponse {
    access_key: CreatedKey,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CreatedKey {
    access_key_id: String,
    secret_access_key: String,
}

pub fn run(credentials: &CredentialsConfig, command: KeyCommand) -> Result<()> {
    match command {
        KeyCommand::List { user } => {
            print!(
                "{}",
                run_key_action(credentials, "list-access-keys", &user, &[])?
            );
        }
        KeyCommand::Create { user, output } => {
            let id = create(credentials, &user, &output)?;
            println!("Key {id} created (saved to {})", output.display());
        }
        KeyCommand::SetStatus { user, id, status } => {
            let status = match status {
                KeyStatus::Active => "Active",
                KeyStatus::Inactive => "Inactive",
            };
            let options = ["--access-key-id", &id, "--status", status];
            run_key_action(credentials, "update-access-key", &user, &options)?;
            println!("Key {id} is {status}");
        }
        KeyCommand::Delete { user, id } => {
            run_key_action(
                credentials,
                "delete-access-key",
                &user,
                &["--access-key-id", &id],
            )?;
            println!("Key {id} deleted");
        }
    }
    Ok(())
}

fn run_key_action(
    credentials: &CredentialsConfig,
    action: &str,
    user: &str,
    options: &[&str],
) -> Result<String> {
    let mut args = vec!["iam", action, "--output", "json", "--user-name", user];
    args.extend_from_slice(options);
    run_aws(credentials, &args)
}

fn create(credentials: &CredentialsConfig, user: &str, output: &Path) -> Result<String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(output)
        .with_context(|| format!("Cannot create key file {}", output.display()))?;
    let result = run_key_action(credentials, "create-access-key", user, &[])
        .and_then(|response| save_created_key(&response, &mut file));
    if result.is_err() {
        std::fs::remove_file(output)
            .with_context(|| format!("Cannot remove key file {}", output.display()))?;
    }
    result
}

/// Errors never contain the response text, which holds the secret.
fn save_created_key(response: &str, file: &mut std::fs::File) -> Result<String> {
    let created: CreatedKeyResponse = serde_json::from_str(response)
        .map_err(|_| anyhow!("Invalid AWS key response; check `keys list` before a retry"))?;
    let key = created.access_key;
    writeln!(
        file,
        "AWS_ACCESS_KEY_ID={}\nAWS_SECRET_ACCESS_KEY={}",
        key.access_key_id, key.secret_access_key
    )
    .and_then(|()| file.sync_all())
    .with_context(|| {
        format!(
            "Key {} was created, but could not be saved; delete it",
            key.access_key_id
        )
    })?;
    Ok(key.access_key_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_file(label: &str) -> (PathBuf, std::fs::File) {
        let path = std::env::temp_dir().join(format!("aws-key-{label}-{}", std::process::id()));
        let file = std::fs::File::create(&path).unwrap();
        (path, file)
    }

    #[test]
    fn saves_the_key_in_the_format_that_credentials_accept() {
        let (path, mut file) = test_file("saved");
        let response = r#"{"AccessKey":{"UserName":"u","AccessKeyId":"AKIATEST","Status":"Active","SecretAccessKey":"a/b+c"}}"#;
        let id = save_created_key(response, &mut file).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();

        let config = CredentialsConfig::parse(&saved).unwrap();
        assert_eq!(id, "AKIATEST");
        assert_eq!(config.access_key_id, "AKIATEST");
        assert_eq!(config.secret_access_key, "a/b+c");
    }

    #[test]
    fn invalid_response_is_not_shown() {
        let (path, mut file) = test_file("invalid");
        let error =
            save_created_key(r#"{"SecretAccessKey":"hidden-value"}"#, &mut file).unwrap_err();
        std::fs::remove_file(path).unwrap();

        assert!(!format!("{error:#}").contains("hidden-value"));
    }
}
