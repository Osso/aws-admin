use anyhow::Result;
use aws_admin::keys::{self, KeyCommand};
use aws_admin::{
    CredentialsConfig, head_object, print_caller_identity, put_s3_get_object_policy,
    s3_get_object_policy,
};
use clap::{Parser, Subcommand};

const DEFAULT_POLICY_NAME: &str = "AllowReadDatabaseBackupsForUploadVerification";

#[derive(Debug, Parser)]
#[command(name = "aws-admin")]
#[command(about = "AWS admin helpers using credentials stored in secrets-broker")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print the caller identity for the configured admin credentials.
    Whoami,
    /// IAM helper commands.
    Iam {
        #[command(subcommand)]
        command: IamCommand,
    },
    /// List, create, deactivate or delete IAM access keys.
    Keys {
        #[command(subcommand)]
        command: KeyCommand,
    },
    /// S3 helper commands.
    S3 {
        #[command(subcommand)]
        command: S3Command,
    },
}

#[derive(Debug, Subcommand)]
enum IamCommand {
    /// Grant s3:GetObject on a bucket's objects to an IAM user.
    GrantS3GetObject {
        #[arg(long)]
        user: String,
        #[arg(long)]
        bucket: String,
        #[arg(long, default_value = DEFAULT_POLICY_NAME)]
        policy_name: String,
        /// Apply the IAM change. Without this, only print the policy document.
        #[arg(long)]
        apply: bool,
    },
}

#[derive(Debug, Subcommand)]
enum S3Command {
    /// Run s3api head-object with the configured admin credentials.
    HeadObject {
        #[arg(long)]
        bucket: String,
        #[arg(long)]
        key: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let credentials = CredentialsConfig::load()?;
    dispatch_command(&credentials, cli.command)
}

fn dispatch_command(credentials: &CredentialsConfig, command: Command) -> Result<()> {
    match command {
        Command::Whoami => print_whoami(credentials),
        Command::Iam { command } => dispatch_iam_command(credentials, command),
        Command::Keys { command } => keys::run(credentials, command),
        Command::S3 { command } => dispatch_s3_command(credentials, command),
    }
}

fn print_whoami(credentials: &CredentialsConfig) -> Result<()> {
    print!("{}", print_caller_identity(credentials)?);
    Ok(())
}

fn dispatch_iam_command(credentials: &CredentialsConfig, command: IamCommand) -> Result<()> {
    match command {
        IamCommand::GrantS3GetObject {
            user,
            bucket,
            policy_name,
            apply,
        } => grant_s3_get_object(credentials, &user, &bucket, &policy_name, apply),
    }
}

fn dispatch_s3_command(credentials: &CredentialsConfig, command: S3Command) -> Result<()> {
    match command {
        S3Command::HeadObject { bucket, key } => {
            print!("{}", head_object(credentials, &bucket, &key)?);
            Ok(())
        }
    }
}

fn grant_s3_get_object(
    credentials: &CredentialsConfig,
    user: &str,
    bucket: &str,
    policy_name: &str,
    apply: bool,
) -> Result<()> {
    if apply {
        put_s3_get_object_policy(credentials, user, bucket, policy_name)?;
        println!("Granted s3:GetObject on s3://{bucket}/* to IAM user {user}");
        return Ok(());
    }

    println!("Dry run. Add --apply to write this inline policy to IAM user {user}.");
    println!("Policy name: {policy_name}");
    println!(
        "{}",
        serde_json::to_string_pretty(&s3_get_object_policy(bucket))?
    );
    Ok(())
}
