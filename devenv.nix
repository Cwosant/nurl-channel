{ pkgs, ... }:
{
  # native dependencies, same as nurl-channel.nix
  packages = with pkgs; [
    pkg-config
    openssl
    libgit2
    zlib
  ];

  languages.rust = {
    enable = true;
    channel = "nightly";
    components = [
      "cargo"
      "rust-src"
      "rustc"
      "rustfmt"
    ];
  };
}
