use aws_admin::{CredentialsConfig, s3_get_object_policy};

#[test]
fn parses_credentials_env_text() {
    let config = CredentialsConfig::parse(
        "AWS_ACCESS_KEY_ID=AKIATEST\nAWS_SECRET_ACCESS_KEY='secret/value'\nAWS_DEFAULT_REGION=us-west-2\n",
    ).unwrap();

    assert_eq!(config.access_key_id, "AKIATEST");
    assert_eq!(config.secret_access_key, "secret/value");
    assert_eq!(config.default_region, "us-west-2");
}

#[test]
fn rejects_credentials_missing_secret_key() {
    let err =
        CredentialsConfig::parse("AWS_ACCESS_KEY_ID=AKIATEST\nAWS_DEFAULT_REGION=us-east-1\n")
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
