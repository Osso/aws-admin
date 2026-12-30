# aws-admin

Install with `./deploy.sh`. Register `/usr/local/bin/aws-admin` for the read-only
secrets-broker record `cli/aws-admin`. Store the entire existing
`~/.config/aws-admin/credentials.env` as its value, in `KEY=VALUE` format.

The record must have `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`. The default
region is `us-east-1` unless `AWS_DEFAULT_REGION` is set in the record. The CLI
passes these values to the `aws` subprocess and does not read credential files.

Use `aws-admin --help` to list commands.
