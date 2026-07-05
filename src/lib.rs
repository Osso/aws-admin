use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialsConfig {
    pub access_key_id: String,
    pub secret_access_key: String,
    pub default_region: String,
}

impl CredentialsConfig {
    pub fn load() -> Result<Self> {
        Self::load_from_path(&default_credentials_path()?)
    }

    pub fn load_from_path(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let values = parse_env_file(&content)?;

        Ok(Self {
            access_key_id: required_value(&values, "AWS_ACCESS_KEY_ID")?,
            secret_access_key: required_value(&values, "AWS_SECRET_ACCESS_KEY")?,
            default_region: values
                .get("AWS_DEFAULT_REGION")
                .cloned()
                .unwrap_or_else(|| "us-east-1".to_string()),
        })
    }

    pub fn apply_to_command(&self, command: &mut Command) {
        command
            .env("AWS_ACCESS_KEY_ID", &self.access_key_id)
            .env("AWS_SECRET_ACCESS_KEY", &self.secret_access_key)
            .env("AWS_DEFAULT_REGION", &self.default_region);
    }
}

pub fn default_credentials_path() -> Result<PathBuf> {
    let config_dir = dirs::config_dir().context("could not find config directory")?;
    Ok(config_dir.join("aws-admin").join("credentials.env"))
}

pub fn s3_get_object_policy(bucket: &str) -> Value {
    json!({
        "Version": "2012-10-17",
        "Statement": [{
            "Sid": "AllowGetUploadedObjectsForVerification",
            "Effect": "Allow",
            "Action": ["s3:GetObject"],
            "Resource": format!("arn:aws:s3:::{bucket}/*")
        }]
    })
}

pub fn put_s3_get_object_policy(
    credentials: &CredentialsConfig,
    user_name: &str,
    bucket: &str,
    policy_name: &str,
) -> Result<()> {
    run_aws(
        credentials,
        &[
            "iam",
            "put-user-policy",
            "--user-name",
            user_name,
            "--policy-name",
            policy_name,
            "--policy-document",
            &s3_get_object_policy(bucket).to_string(),
        ],
    )?;
    Ok(())
}

pub fn print_caller_identity(credentials: &CredentialsConfig) -> Result<String> {
    run_aws(credentials, &["sts", "get-caller-identity"])
}

pub fn head_object(credentials: &CredentialsConfig, bucket: &str, key: &str) -> Result<String> {
    run_aws(
        credentials,
        &["s3api", "head-object", "--bucket", bucket, "--key", key],
    )
}

fn parse_env_file(content: &str) -> Result<HashMap<String, String>> {
    let mut values = HashMap::new();
    for (line_number, raw_line) in content.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            bail!(
                "invalid credentials.env line {}: missing '='",
                line_number + 1
            );
        };
        values.insert(key.trim().to_string(), unquote(value.trim()));
    }
    Ok(values)
}

fn required_value(values: &HashMap<String, String>, key: &str) -> Result<String> {
    let Some(value) = values.get(key) else {
        bail!("missing required {key} in credentials.env");
    };
    if value.is_empty() {
        bail!("{key} in credentials.env is empty");
    }
    Ok(value.clone())
}

fn unquote(value: &str) -> String {
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        if (bytes[0] == b'\"' && bytes[value.len() - 1] == b'\"')
            || (bytes[0] == b'\'' && bytes[value.len() - 1] == b'\'')
        {
            return value[1..value.len() - 1].to_string();
        }
    }
    value.to_string()
}

fn run_aws(credentials: &CredentialsConfig, args: &[&str]) -> Result<String> {
    let mut command = Command::new("aws");
    command.args(args);
    credentials.apply_to_command(&mut command);

    let output = command
        .output()
        .with_context(|| format!("failed to execute aws {}", args.join(" ")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("aws {} failed: {}", args.join(" "), stderr.trim());
    }

    String::from_utf8(output.stdout).context("aws CLI returned non-UTF-8 stdout")
}
