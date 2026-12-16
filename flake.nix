# flake for building nurl-channel
{
  description = "nurl-channel is a pinning tool built on top of nurl";

  inputs = {
    # nixpkgs
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.zst";
    # crane to build rust with nix dependencies
    crane.url = "github:ipetkov/crane";
    # our bootstrap
    pastry = {
      url = "github:Cwosant/pastry";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # our nurl-lib fork
    nurl = {
      url = "github:Cwosant/nurl";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # required by devenv for nightly rust
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  # add our cache as substituters
  nixConfig = {
    extra-substituters = [ "https://nurl-channel.cachix.org" ];
    extra-trusted-public-keys = [
      "nurl-channel.cachix.org-1:hua1MjzFYZh1NSefBTW5ccH+bmTylwcTG1b4qxUPdUs="
    ];
  };

  outputs =
    inputs@{
      pastry,
      nurl,
      crane,
      ...
    }:
    pastry.lib.mkFlake inputs {
      imports = [
        ./tests
        ./modules
      ]
      # use all pastry modules
      ++ builtins.attrValues pastry.flakeModules;
      # set pastry
      pastry = {
        # format with rust
        fmt.extraConfig.programs.rustfmt.enable = true;
        # add nurl-channel as output
        packages = {
          paths = [
            ./nurl-channel.nix
          ];
          specialArgs = { pkgs, ... }: {
            craneLib = crane.mkLib pkgs;
            nurl-src = inputs.nurl;
          };
        };
        # will set cache and set support for devenv at the same time
        flake.root = ./.;
      };
    };
}
