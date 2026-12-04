#!/bin/sh
# Generate the Rust API reference into public/rustdoc so the public docs
# can link to it at /rustdoc/app/index.html. Generated output is not
# committed (see .gitignore); run this before packaging a release.
set -e
cargo doc --no-deps --locked
rm -rf public/rustdoc
cp -r target/doc public/rustdoc
echo "Rust API reference published at /rustdoc/app/index.html"
