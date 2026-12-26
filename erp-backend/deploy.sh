#!/usr/bin/env bash
set -e

echo "Building erp-backend for ARM64..."
cargo lambda build --release --arm64 --package erp-backend

echo "Deploying erp-backend to AWS Lambda..."
cd "$(dirname "$0")"
cargo lambda deploy erp-backend

echo "Backend deployed successfully!"
