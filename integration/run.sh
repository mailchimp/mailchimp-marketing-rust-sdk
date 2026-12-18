#!/usr/bin/env bash
# Package the SDK crate the way cargo publish does, extract the .crate into
# this separate crate, and run the integration tests against the live API.
#
# Required environment variables:
#   MAILCHIMP_MARKETING_INTEGRATION_TEST_TOKEN  API token for the test account
#   MAILCHIMP_MARKETING_INTEGRATION_TEST_EMAIL  An address on a real domain; tests add +tags to it
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"

: "${MAILCHIMP_MARKETING_INTEGRATION_TEST_TOKEN:?MAILCHIMP_MARKETING_INTEGRATION_TEST_TOKEN must be set}"
: "${MAILCHIMP_MARKETING_INTEGRATION_TEST_EMAIL:?MAILCHIMP_MARKETING_INTEGRATION_TEST_EMAIL must be set}"

# Share one target directory so dependencies build once.
export CARGO_TARGET_DIR="$root/target"

cd "$root"
rm -rf "$CARGO_TARGET_DIR/package"
cargo package --allow-dirty

crate_file="$(ls "$CARGO_TARGET_DIR"/package/mailchimp_marketing-*.crate)"

cd "$here"
rm -rf sdk Cargo.lock
mkdir sdk
tar -xzf "$crate_file" -C sdk --strip-components=1
cargo test --test integration -- --nocapture
