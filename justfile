set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

default:
    @just --list

check:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo test --workspace

fmt-check:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo fmt --all --check

smoke:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo run -p sanctuarycraft-app -- --smoke

run-gui:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo run -p sanctuarycraft-app

run-mcp:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo run -p sanctuarycraft-mcp -- mcp

seed-demo:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo run -p sanctuarycraft-mcp -- demo

build-release:
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"; cargo build --release --workspace
