{
  lib,
  rustPlatform,
  makeWrapper,
  yt-dlp,
  ffmpeg,
  deno,
  python3,
}:

rustPlatform.buildRustPackage {
  pname = "tg-media-bot";
  # Keep in sync with Cargo.toml (and release tags).
  version = "1.5.18";

  src = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ../../Cargo.toml
      ../../Cargo.lock
      ../../plugins
      ../../src
    ];
  };

  cargoLock.lockFile = ../../Cargo.lock;

  nativeBuildInputs = [ makeWrapper ];

  # yt-dlp is the download engine; ffmpeg/ffprobe transcode and probe; deno
  # executes YouTube's JS challenges (see README "Run without Docker").
  postInstall = ''
    wrapProgram $out/bin/tg-media-bot \
      --prefix PATH : ${lib.makeBinPath [ yt-dlp ffmpeg deno python3 ]}
    install -Dm755 plugins/vk_audio.py $out/share/tg-media-bot/plugins/vk_audio.py
    install -Dm755 plugins/spotify.py $out/share/tg-media-bot/plugins/spotify.py
  '';

  # No Rust tests are wired here; CI runs `cargo test --locked` in-tree.
  doCheck = false;

  meta = {
    description = "Lightweight self-hosted Telegram media downloader bot (yt-dlp + ffmpeg)";
    license = lib.licenses.mit;
    mainProgram = "tg-media-bot";
  };
}