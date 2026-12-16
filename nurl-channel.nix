# nurl-channel
# follow channels and git sources, and generate the nurl fetcher files
# NOTE : at runtime, nurl calls `nix` : it must be in PATH.
{
  lib,
  symlinkJoin,
  craneLib,
  pkg-config,
  makeWrapper,
  nurl-src,
  nix,
  openssl,
  libgit2,
  zlib,
  ...
}:
let
  pname = "nurl-channel";
  exe = "nuch"; # shorter command name
  toml = lib.fromTOML (builtins.readFile ./nurl-channel/Cargo.toml);
  src = craneLib.cleanCargoSource ./nurl-channel;

  # build unwrapped first to avoid unecessary rebuilds when changing paths
  unwrapped =
    let
      # use the flake input as the checkout of the nurl git dependency
      cargoVendorDir = craneLib.vendorCargoDeps {
        inherit src;
        overrideVendorGitCheckout =
          ps: drv:
          if lib.any (p: lib.hasPrefix "git+https://github.com/MadMcCrow/nurl" p.source) ps then
            drv.overrideAttrs (_: {
              src = nurl-src;
            })
          else
            drv;
      };
      commonArgs = {
        inherit src cargoVendorDir;
        inherit (toml.package) name version;
        strictDeps = true;
        nativeBuildInputs = [
          pkg-config
          makeWrapper
        ];
        buildInputs = [
          openssl
          libgit2
          zlib
        ];
        # try to build without location details (stack trace) for smaller binary
        # RUSTFLAGS = "-ZLocation-detail=none";
        # Only supported by nightly rust, and it would require extra packaging work
      };
    in
    craneLib.buildPackage (
      commonArgs
      // {
        pname = "${toml.package.name}-unwrapped";
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        meta = {
          description = "Follow channels and git sources, and generate nurl fetcher files";
          license = lib.licenses.mit;
          mainProgram = toml.package.name;
          platforms = lib.platforms.unix;
        };
      }
    );

in
symlinkJoin {
  name = "nurl-channel";
  paths = [ unwrapped ];
  nativeBuildInputs = [ makeWrapper ];

  postBuild = ''
    # Remove the symlink to the old binary name from the output
    rm $out/bin/nurl-channel
    # Create the renamed wrapper pointing directly to the unwrapped store path
    # and make sure nix is in the path, and absolutely nothing else
    makeWrapper ${lib.getExe unwrapped} $out/bin/${exe} \
          --set PATH ${lib.makeBinPath [ nix ]}
  '';
  # inherit meta, override mainProgram
  meta = unwrapped.meta // {
    mainProgram = exe;
  };
}
