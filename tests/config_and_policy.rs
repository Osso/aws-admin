use aws_admin::{CredentialsConfig, s3_get_object_policy};
use std::fs;

#[test]
fn loads_credentials_env_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("credentials.env");
    fs::write(
        &path,
        "AWS_ACCESS_KEY_ID=AKIATEST\nAWS_SECRET_ACCESS_KEY=secret/value\nAWS_DEFAULT_REGION=us-east-1\n",
    )
    .unwrap();

    let config = CredentialsConfig::load_from_path(&path).unwrap();

    assert_eq!(config.access_key_id, "AKIATEST");
    assert_eq!(config.secret_access_key, "secret/value");
    assert_eq!(config.default_region, "us-east-1");
}

#[test]
fn rejects_credentials_file_missing_secret_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("credentials.env");
    fs::write(
        &path,
        "AWS_ACCESS_KEY_ID=AKIATEST\nAWS_DEFAULT_REGION=us-east-1\n",
    )
    .unwrap();

    let err = CredentialsConfig::load_from_path(&path)
        .unwrap_err()
        .to_string();

    assert!(err.contains("AWS_SECRET_ACCESS_KEY"));
}

#[test]
fn generates_minimal_s3_get_object_policy() {
    let policy = s3_get_object_policy("gc-db-backups");

    assert_eq!(
        policy,
        serde_json::json!({
            "Version": "2012-10-17",
            "Statement": [{
                "Sid": "AllowGetUploadedObjectsForVerification",
                "Effect": "Allow",
                "Action": ["s3:GetObject"],
                "Resource": "arn:aws:s3:::gc-db-backups/*"
            }]
        })
    );
}
