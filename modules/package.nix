# nixos module for adding nurl-channel as a program in the system;
{
  self,
  name,
  ...
}:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.${name}.package;
in
{
  # implementation
  config = lib.mkIf (config.${name}.enable && cfg.enable) {
    # whether linux or darwin, it's the same option :
    # https://nix-darwin.github.io/nix-darwin/manual/#opt-environment.systemPackages
    # https://search.nixos.org/options?channel=26.05&query=systemPackages&type=options
    environment.systemPackages = [
      self.packages.${pkgs.stdenv.hostPlatform.system}.nurl-channel
    ];
  };
}
