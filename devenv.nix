{ pkgs, ... }:

{
  languages.rust.enable = true;

  # Runtime tools used by local runs/tests.
  packages = [
    pkgs.yt-dlp
    pkgs.ffmpeg
    pkgs.deno
  ];

  tasks = {
    "cargo:fmt".exec = "cargo fmt --all";
    "cargo:lint".exec = "cargo clippy --locked --all-targets -- -D warnings";
    "cargo:test".exec = "cargo test --locked";
    "cargo:check" = {
      exec = "cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked";
      before = [ "devenv:enterTest" ];
    };
  };
}
